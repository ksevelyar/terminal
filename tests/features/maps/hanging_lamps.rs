use avian3d::prelude::*;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput, NativeKey};
use bevy::prelude::*;
use bevy::world_serialization::{WorldAssetRoot, WorldInstanceReady};
use std::time::Duration;
use terminal::app::build_test_app;
use terminal::maps::build_test_room;
use terminal::state::GameState;

use super::super::support;
use super::super::support::{FIXED_TIMESTEP_SECONDS, find_named_body, shoot_entity};

struct SwingSample {
    horizontal_displacement: Vec2,
}

struct SwingTrace {
    samples: Vec<SwingSample>,
}

fn record_shade_swing(app: &mut App, shade: Entity, duration_seconds: f64) -> SwingTrace {
    let rest_position = app
        .world()
        .get::<GlobalTransform>(shade)
        .expect("shade transform")
        .translation();
    let sample_count = (duration_seconds / FIXED_TIMESTEP_SECONDS) as usize;
    let mut samples = Vec::with_capacity(sample_count);
    for _ in 0..sample_count {
        let position = app
            .world()
            .get::<GlobalTransform>(shade)
            .expect("shade transform")
            .translation();
        let displacement = position - rest_position;
        samples.push(SwingSample {
            horizontal_displacement: Vec2::new(displacement.x, displacement.z),
        });
        app.update();
    }
    SwingTrace { samples }
}

fn find_swing_zero_crossings(displacement: &[f32]) -> Vec<usize> {
    let mut crossings = Vec::new();
    for sample_index in 1..displacement.len() {
        if displacement[sample_index - 1] * displacement[sample_index] < 0.0 {
            crossings.push(sample_index);
        }
    }
    crossings
}

fn find_half_swing_peaks(displacement: &[f32]) -> Vec<(f64, f32)> {
    let zero_crossings = find_swing_zero_crossings(displacement);
    let mut segment_bounds = Vec::new();
    let mut previous_bound = 0;
    for &crossing in &zero_crossings {
        segment_bounds.push((previous_bound, crossing));
        previous_bound = crossing;
    }
    segment_bounds.push((previous_bound, displacement.len()));
    let mut peaks = Vec::new();
    for (segment_start, segment_end) in segment_bounds {
        let Some((peak_index, _)) = displacement[segment_start..segment_end]
            .iter()
            .enumerate()
            .max_by(|left, right| left.1.abs().total_cmp(&right.1.abs()))
        else {
            continue;
        };
        if displacement[segment_start + peak_index].abs() < 0.005 {
            continue;
        }
        peaks.push((
            (segment_start + peak_index) as f64 * FIXED_TIMESTEP_SECONDS,
            displacement[segment_start + peak_index],
        ));
    }
    peaks
}

fn expected_period_seconds() -> f64 {
    2.0 * std::f64::consts::PI * (2.2f64 / 9.8).sqrt()
}
const PERIOD_TOLERANCE: f64 = 0.25;
const MINIMUM_COMPLETE_SWING_COUNT: usize = 5;

fn create_lamp_test_app() -> App {
    let fixed_timestep = Duration::from_secs_f64(FIXED_TIMESTEP_SECONDS);
    let mut app = build_test_app(build_test_room());
    app.insert_resource(Time::<Fixed>::from_duration(fixed_timestep));
    app
}

fn record_shot_swing_trace(app: &mut App, shade: Entity) -> Vec<f32> {
    let shot_direction = shoot_entity(app, shade);
    let swing_horizontal_direction = Vec2::new(shot_direction.x, shot_direction.z).normalize();
    let trace = record_shade_swing(app, shade, 15.0);
    trace
        .samples
        .iter()
        .map(|sample| sample.horizontal_displacement.dot(swing_horizontal_direction))
        .collect()
}

fn descendant_named(app: &App, root: Entity, expected: &str) -> Entity {
    let mut pending = vec![root];
    while let Some(entity) = pending.pop() {
        if app
            .world()
            .get::<Name>(entity)
            .is_some_and(|name| name.as_str() == expected)
        {
            return entity;
        }
        if let Some(children) = app.world().get::<Children>(entity) {
            pending.extend(children.iter());
        }
    }
    panic!("expected {expected} below {root:?}")
}

fn position(app: &App, entity: Entity) -> Vec3 {
    app.world()
        .get::<GlobalTransform>(entity)
        .expect("entity transform")
        .translation()
}

#[test]
fn section_contains_reusable_hanging_lamps() {
    let mut app = create_lamp_test_app();
    let lamps: Vec<Entity> = app
        .world_mut()
        .query::<(Entity, &Name)>()
        .iter(app.world())
        .filter_map(|(entity, name)| (name.as_str() == "Hanging lamp").then_some(entity))
        .collect();
    assert_eq!(lamps.len(), 4);
    for lamp in &lamps {
        let shade = descendant_named(&app, *lamp, "Lamp shade");
        assert_eq!(app.world().get::<RigidBody>(shade), Some(&RigidBody::Dynamic));
        descendant_named(&app, *lamp, "Lamp | cable");
        descendant_named(&app, shade, "Lamp | spotlight");
    }
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::GameOver);
    app.update();
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(KeyboardInput {
            key_code: KeyCode::Space,
            logical_key: Key::Unidentified(NativeKey::Unidentified),
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    app.update();
    app.update();
    assert_eq!(*app.world().resource::<State<GameState>>().get(), GameState::Playing);
    let lamp_count = app
        .world_mut()
        .query::<&Name>()
        .iter(app.world())
        .filter(|name| name.as_str() == "Hanging lamp")
        .count();
    assert_eq!(lamp_count, lamps.len(), "restarting must not duplicate lamps");
}

#[test]
fn lamps_swing_independently_and_their_parts_stay_connected() {
    let mut app = create_lamp_test_app();
    let shade = find_named_body(&mut app, "Lamp shade");
    let other = app
        .world_mut()
        .query_filtered::<(Entity, &Name), With<RigidBody>>()
        .iter(app.world())
        .find_map(|(entity, name)| (entity != shade && name.as_str() == "Lamp shade").then_some(entity))
        .expect("a second lamp should exist");
    let root = app
        .world()
        .get::<ChildOf>(shade)
        .expect("shade belongs to a lamp")
        .parent();
    let pivot = descendant_named(&app, root, "Lamp pivot");
    let last_link = descendant_named(&app, root, "Lamp cable link 21");
    let spotlight = descendant_named(&app, shade, "Lamp | spotlight");
    let pivot_start = position(&app, pivot);
    let shade_start = position(&app, shade);
    let other_start = position(&app, other);
    let light_offset = position(&app, spotlight) - shade_start;
    shoot_entity(&mut app, shade);
    let mut maximum_swing = 0.0f32;
    for _ in 0..(2.0 / FIXED_TIMESTEP_SECONDS) as usize {
        app.update();
        let shade_position = position(&app, shade);
        maximum_swing = maximum_swing.max(shade_position.xz().distance(shade_start.xz()));
        assert!(position(&app, pivot).distance(pivot_start) < 0.001);
        assert!(position(&app, other).distance(other_start) < 0.02);
        assert!(position(&app, last_link).distance(shade_position) < 0.12);
        let light_distance = position(&app, spotlight).distance(shade_position);
        assert!((light_distance - light_offset.length()).abs() < 0.01);
    }
    assert!(maximum_swing > 0.1, "the shot lamp should visibly swing");
}

fn author_longer_lamp(
    event: On<WorldInstanceReady>,
    children: Query<&Children>,
    names: Query<&Name>,
    mut transforms: Query<&mut Transform>,
) {
    if !names
        .get(event.entity)
        .is_ok_and(|name| name.as_str() == "Cable length scenario")
    {
        return;
    }
    let lamp = children
        .iter_descendants(event.entity)
        .find(|entity| names.get(*entity).is_ok_and(|name| name.as_str() == "Hanging lamp"))
        .expect("a lamp should be present");
    for entity in children.iter_descendants(lamp) {
        let Ok(name) = names.get(entity) else { continue };
        let mut transform = transforms.get_mut(entity).expect("authored lamp part transform");
        match name.as_str() {
            "Cable bottom" => transform.translation.y = -3.2,
            "Lamp shade" => transform.translation.y = -3.25,
            "Lamp | cable" => {
                transform.translation.y = -1.6;
                transform.scale.y = 3.2 / 2.2;
            }
            _ => {}
        }
    }
}

fn measured_swing_period(app: &mut App, shade: Entity) -> f64 {
    let displacement = record_shot_swing_trace(app, shade);
    let crossings = find_swing_zero_crossings(&displacement);
    assert!(crossings.len() >= 3, "not enough swing crossings: {crossings:?}");
    let elapsed = (crossings[crossings.len() - 1] - crossings[0]) as f64 * FIXED_TIMESTEP_SECONDS;
    elapsed * 2.0 / (crossings.len() - 1) as f64
}

#[test]
fn authored_cable_length_changes_swing() {
    let mut app = create_lamp_test_app();
    let old_room = app
        .world_mut()
        .query::<(Entity, &Name)>()
        .iter(app.world())
        .find_map(|(entity, name)| (name.as_str() == "Control room").then_some(entity))
        .expect("test room should be loaded");
    app.world_mut().despawn(old_room);
    app.add_observer(author_longer_lamp);
    let scene = app
        .world()
        .resource::<AssetServer>()
        .load("levels/test-room.glb#Scene0");
    app.world_mut().spawn((
        Name::new("Cable length scenario"),
        WorldAssetRoot(scene),
        Transform::IDENTITY,
    ));
    for _ in 0..1000 {
        app.update();
        let count = app
            .world_mut()
            .query_filtered::<&Name, With<RigidBody>>()
            .iter(app.world())
            .filter(|name| name.as_str() == "Lamp shade")
            .count();
        if count == 4 {
            break;
        }
        std::thread::yield_now();
    }
    app.update();
    let shades: Vec<(Entity, f32)> = app
        .world_mut()
        .query_filtered::<(Entity, &Name, &GlobalTransform), With<RigidBody>>()
        .iter(app.world())
        .filter(|(_, name, _)| name.as_str() == "Lamp shade")
        .map(|(entity, _, transform)| (entity, transform.translation().y))
        .collect();
    assert_eq!(shades.len(), 4, "authored lamps should initialize");
    let long = shades
        .iter()
        .min_by(|left, right| left.1.total_cmp(&right.1))
        .expect("long lamp")
        .0;
    let short = shades
        .iter()
        .max_by(|left, right| left.1.total_cmp(&right.1))
        .expect("short lamp")
        .0;
    let long_root = app.world().get::<ChildOf>(long).expect("long lamp root").parent();
    let short_root = app.world().get::<ChildOf>(short).expect("short lamp root").parent();
    let long_top = descendant_named(&app, long_root, "Cable top");
    let long_bottom = descendant_named(&app, long_root, "Cable bottom");
    let short_top = descendant_named(&app, short_root, "Cable top");
    let short_bottom = descendant_named(&app, short_root, "Cable bottom");
    assert!((position(&app, long_top).distance(position(&app, long_bottom)) - 3.2).abs() < 0.01);
    assert!((position(&app, short_top).distance(position(&app, short_bottom)) - 2.2).abs() < 0.01);
    for (root, expected_length) in [(long_root, 3.2), (short_root, 2.2)] {
        let visible_length: f32 = app
            .world()
            .get::<Children>(root)
            .expect("lamp children")
            .iter()
            .filter(|entity| app.world().get::<Mesh3d>(*entity).is_some())
            .map(|entity| {
                app.world()
                    .get::<Transform>(entity)
                    .expect("cable segment transform")
                    .scale
                    .y
                    * 2.2
            })
            .sum();
        assert!(
            (visible_length - expected_length).abs() < 0.02,
            "visible cable length {visible_length}"
        );
    }
    let long_period = measured_swing_period(&mut app, long);
    let short_period = measured_swing_period(&mut app, short);
    assert!(
        long_period > short_period,
        "long cable period {long_period} should exceed short cable period {short_period}"
    );
    for (period, length) in [(long_period, 3.2f64), (short_period, 2.2)] {
        let expected = 2.0 * std::f64::consts::PI * (length / 9.8).sqrt();
        assert!(
            (period - expected).abs() <= expected * PERIOD_TOLERANCE,
            "period {period} for length {length}"
        );
    }
}

#[test]
fn shooting_lamp_cable_makes_lamp_swing() {
    let mut app = create_lamp_test_app();
    let cable_link = find_named_body(&mut app, "Lamp cable link 11");
    let cable_position = app
        .world()
        .get::<GlobalTransform>(cable_link)
        .expect("cable transform")
        .translation();
    let shade = app
        .world_mut()
        .query_filtered::<(Entity, &Name, &GlobalTransform), With<RigidBody>>()
        .iter(app.world())
        .filter(|(_, name, _)| name.as_str() == "Lamp shade")
        .min_by(|(_, _, left), (_, _, right)| {
            left.translation()
                .xz()
                .distance_squared(cable_position.xz())
                .total_cmp(&right.translation().xz().distance_squared(cable_position.xz()))
        })
        .map(|(entity, _, _)| entity)
        .expect("a shade should hang from the cable");
    shoot_entity(&mut app, cable_link);
    let trace = record_shade_swing(&mut app, shade, 5.0);
    let displacement = trace
        .samples
        .iter()
        .map(|sample| sample.horizontal_displacement.length())
        .fold(0.0, f32::max);
    assert!(
        displacement > 0.02,
        "shooting the cable should make the shade swing, got {displacement}"
    );
}

#[test]
fn lamp_hangs_still_on_spawn() {
    let mut app = create_lamp_test_app();
    let shade = find_named_body(&mut app, "Lamp shade");

    let settling_deadline = 1.0;
    support::assert_settles(&mut app, shade, settling_deadline);
}

#[test]
fn lamp_completes_five_swings_within_fifteen_seconds() {
    let mut app = create_lamp_test_app();
    let shade = find_named_body(&mut app, "Lamp shade");

    let displacement = record_shot_swing_trace(&mut app, shade);
    let peaks = find_half_swing_peaks(&displacement);
    let required_peak_count = MINIMUM_COMPLETE_SWING_COUNT * 2;
    assert!(
        peaks.len() >= required_peak_count,
        "lamp should complete {MINIMUM_COMPLETE_SWING_COUNT} swings after a shot, got {peaks:?}"
    );
    let swing_peaks = &peaks[..required_peak_count];
    for peak_pair in swing_peaks.windows(2) {
        assert!(
            peak_pair[0].1.signum() != peak_pair[1].1.signum(),
            "successive swing peaks should alternate sides, got {swing_peaks:?}"
        );
    }
}

#[test]
fn lamp_swing_period_matches_cable_length() {
    let mut app = create_lamp_test_app();
    let shade = find_named_body(&mut app, "Lamp shade");

    let displacement = record_shot_swing_trace(&mut app, shade);
    let crossings = find_swing_zero_crossings(&displacement);
    assert!(
        crossings.len() >= 3,
        "not enough zero crossings to measure a period: {crossings:?}"
    );
    let crossing_times: Vec<f64> = crossings
        .iter()
        .map(|&index| index as f64 * FIXED_TIMESTEP_SECONDS)
        .collect();
    let mut half_periods = Vec::new();
    for pair in crossing_times.windows(2) {
        half_periods.push(pair[1] - pair[0]);
    }
    let average_half_period = half_periods.iter().sum::<f64>() / half_periods.len() as f64;
    let measured_period = average_half_period * 2.0;
    let expected_period = expected_period_seconds();
    assert!(
        (measured_period - expected_period).abs() <= expected_period * PERIOD_TOLERANCE,
        "swing period {measured_period:.3}s should match cable length period {expected_period:.3}s within {}%",
        PERIOD_TOLERANCE * 100.0
    );
}

#[test]
fn lamp_swing_amplitude_decays_monotonically() {
    let mut app = create_lamp_test_app();
    let shade = find_named_body(&mut app, "Lamp shade");

    let displacement = record_shot_swing_trace(&mut app, shade);
    let peaks = find_half_swing_peaks(&displacement);
    assert!(peaks.len() >= 4, "expected at least 4 half-swing peaks, got {peaks:?}");
    let same_sign_peak_pairs: Vec<(f64, f32, f64, f32)> = peaks
        .windows(3)
        .filter(|triple| triple[0].1.signum() == triple[2].1.signum())
        .map(|triple| (triple[0].0, triple[0].1, triple[2].0, triple[2].1))
        .collect();
    assert!(
        same_sign_peak_pairs.len() >= 3,
        "expected at least 3 same-sign peak pairs, got {same_sign_peak_pairs:?}"
    );
    for (previous_time, previous_peak, peak_time, peak) in same_sign_peak_pairs {
        assert!(
            peak.abs() < previous_peak.abs(),
            "full-swing peaks should decay monotonically, got {previous_peak} at {previous_time}s then {peak} at {peak_time}s"
        );
    }
}

#[test]
fn lamp_swing_amplitude_matches_bullet_momentum() {
    let mut app = create_lamp_test_app();
    let shade = find_named_body(&mut app, "Lamp shade");

    let displacement = record_shot_swing_trace(&mut app, shade);
    let first_peak = displacement
        .iter()
        .fold(0.0f32, |maximum, value| maximum.max(value.abs()));
    assert!(
        first_peak >= 0.1,
        "bullet momentum should produce a clearly visible swing, first peak was {first_peak}"
    );
    let maximum_safe_horizontal_displacement = 2.0;
    assert!(
        first_peak <= maximum_safe_horizontal_displacement,
        "lamp should not slam the ceiling after a shot, first peak was {first_peak}"
    );
}

#[test]
fn shot_lamp_settles_within_documented_time() {
    let mut app = create_lamp_test_app();
    let shade = find_named_body(&mut app, "Lamp shade");

    support::shoot_and_assert_kick_speed(&mut app, shade, 4.0);
    let visible_swing_duration = 30.0;
    let visible_swing_steps = (visible_swing_duration / FIXED_TIMESTEP_SECONDS) as usize;
    for _ in 0..visible_swing_steps {
        app.update();
        assert!(
            app.world().get::<Sleeping>(shade).is_none(),
            "lamp should still be swinging through {MINIMUM_COMPLETE_SWING_COUNT} visible swings after the shot"
        );
    }
    let settling_deadline = 50.0;
    let remaining_settling_duration = settling_deadline - visible_swing_duration;
    support::assert_settles(&mut app, shade, remaining_settling_duration);
}
