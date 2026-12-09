use super::super::support::{TEST_ROOM_STEP_HEIGHT, prepare_movement_test};
use avian3d::prelude::{Collider, ShapeCastConfig, SpatialQuery, SpatialQueryFilter};
use bevy::ecs::system::RunSystemOnce;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput, NativeKey};
use bevy::prelude::*;
use terminal::maps::build_test_room;
use terminal::player::{CameraState, Player};
use terminal::ragdoll::OwnedByCharacter;

const WALK_RECORDING_UPDATES: usize = 1024;
const PLAYER_EYE_HEIGHT: f32 = 1.9;

fn find_player_entity(app: &mut App) -> Entity {
    app.world_mut()
        .query_filtered::<Entity, With<Player>>()
        .single(app.world_mut())
        .expect("one player should spawn")
}

fn read_player_translation(app: &mut App) -> Vec3 {
    let player = find_player_entity(app);
    app.world()
        .get::<Transform>(player)
        .expect("player transform should exist")
        .translation
}

fn aim_player_yaw(app: &mut App, yaw: f32) {
    let player = find_player_entity(app);
    app.world_mut()
        .get_mut::<CameraState>(player)
        .expect("player camera state should exist")
        .yaw = yaw;
}

fn send_key(app: &mut App, key_code: KeyCode, state: ButtonState) {
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(KeyboardInput {
            key_code,
            logical_key: Key::Unidentified(NativeKey::Unidentified),
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
}

fn press_forward(app: &mut App) {
    send_key(app, KeyCode::KeyW, ButtonState::Pressed);
}

fn record_player_walk(app: &mut App, start: Vec3, destination_z: f32) -> Vec<(Vec3, f32)> {
    let player = find_player_entity(app);
    app.world_mut()
        .get_mut::<Transform>(player)
        .expect("player should exist")
        .translation = start;
    aim_player_yaw(app, 0.0);
    press_forward(app);

    let mut samples = Vec::new();
    println!("elapsed_seconds,x,y,z,distance_to_surface");
    for _ in 0..WALK_RECORDING_UPDATES {
        app.update();
        let position = read_player_translation(app);
        let distance_to_surface = app
            .world_mut()
            .run_system_once(
                move |spatial_query: SpatialQuery, bodies: Query<Entity, With<OwnedByCharacter>>| {
                    let filter = SpatialQueryFilter::from_excluded_entities(bodies.iter().chain([player]));
                    let radius = 0.4;
                    let height = 2.0;
                    let shape = Collider::capsule(radius, height - 2.0 * radius);
                    let center = position + Vec3::Y * (height / 2.0 - PLAYER_EYE_HEIGHT);
                    spatial_query
                        .cast_shape(
                            &shape,
                            center,
                            Quat::IDENTITY,
                            Dir3::NEG_Y,
                            &ShapeCastConfig::from_max_distance(10.0),
                            &filter,
                        )
                        .map(|hit| hit.distance)
                },
            )
            .expect("ground query should run")
            .expect("test room should have a surface below the player");
        let elapsed = app.world().resource::<Time>().elapsed_secs();
        println!(
            "{elapsed:.3},{:.4},{:.4},{:.4},{distance_to_surface:.4}",
            position.x, position.y, position.z
        );
        samples.push((position, distance_to_surface));
        if position.z <= destination_z {
            break;
        }
    }
    samples
}

#[test]
fn player_walks_up_staircase() {
    let mut app = prepare_movement_test(build_test_room());
    let samples = record_player_walk(&mut app, Vec3::new(0.0, 2.0, 9.0), 2.4);
    let final_position = samples.last().expect("player movement should be recorded").0;
    assert!(
        final_position.z <= 2.4 && final_position.y > 5.4,
        "player should reach the platform, ended at {final_position:?}"
    );
    let largest_step = samples
        .windows(2)
        .map(|pair| pair[1].0.y - pair[0].0.y)
        .fold(0.0_f32, f32::max);
    assert!(
        largest_step < TEST_ROOM_STEP_HEIGHT / 2.0,
        "player jumped {largest_step:.3} m in one 16 ms update while ascending a {TEST_ROOM_STEP_HEIGHT:.3} m step"
    );
}

#[test]
fn player_walks_down_staircase() {
    let mut app = prepare_movement_test(build_test_room());
    let platform_height = 2.0 + 18.0 * TEST_ROOM_STEP_HEIGHT;
    let samples = record_player_walk(&mut app, Vec3::new(0.0, platform_height, 2.0), -12.6);
    let final_position = samples.last().expect("player movement should be recorded").0;
    assert!(
        final_position.z <= -12.6 && (final_position.y - 2.0).abs() < 0.05,
        "player should reach the floor, ended at {final_position:?}"
    );
    let largest_gap = samples
        .iter()
        .filter(|(position, _)| position.z >= -7.26)
        .map(|(_, distance_to_surface)| *distance_to_surface)
        .fold(0.0_f32, f32::max);
    assert!(
        largest_gap <= TEST_ROOM_STEP_HEIGHT,
        "player's collision shape was {largest_gap:.3} m above the staircase while descending steps {TEST_ROOM_STEP_HEIGHT:.3} m high"
    );
}

fn place_player(app: &mut App, position: Vec3, yaw: f32) {
    let player = find_player_entity(app);
    app.world_mut()
        .get_mut::<Transform>(player)
        .expect("player transform should exist")
        .translation = position;
    aim_player_yaw(app, yaw);
}

#[test]
fn player_walks_off_platform() {
    let mut app = prepare_movement_test(build_test_room());
    let platform_eye_height = 2.0 + 18.0 * TEST_ROOM_STEP_HEIGHT;
    place_player(
        &mut app,
        Vec3::new(0.0, platform_eye_height, 0.0),
        -std::f32::consts::FRAC_PI_2,
    );
    press_forward(&mut app);
    let mut left_edge = false;
    for _ in 0..180 {
        app.update();
        let position = read_player_translation(&mut app);
        left_edge |= position.x > 1.5;
        if left_edge && position.y < 2.1 {
            assert!(position.y > 1.9, "player should land on the floor, got {position:?}");
            return;
        }
    }
    panic!("player should walk off the platform and land on the floor");
}

#[test]
fn player_jumps_off_platform() {
    let mut app = prepare_movement_test(build_test_room());
    let platform_eye_height = 2.0 + 18.0 * TEST_ROOM_STEP_HEIGHT;
    place_player(
        &mut app,
        Vec3::new(0.0, platform_eye_height, 0.0),
        -std::f32::consts::FRAC_PI_2,
    );
    press_forward(&mut app);
    send_key(&mut app, KeyCode::Space, ButtonState::Pressed);
    let mut highest = platform_eye_height;
    let mut left_edge = false;
    let mut landed = false;
    for _ in 0..180 {
        app.update();
        let position = read_player_translation(&mut app);
        highest = highest.max(position.y);
        left_edge |= position.x > 1.5;
        if left_edge && position.y < 2.1 {
            landed = position.y > 1.9;
            break;
        }
    }
    let jump_height = highest - platform_eye_height;
    assert!(
        (jump_height - 1.0).abs() <= 0.08,
        "jump should rise 1.0 m, rose {jump_height:.3} m"
    );
    assert!(
        left_edge && landed,
        "player should clear the edge and land on the floor"
    );
}

fn assert_obstacle_exists(app: &mut App) {
    let hit = app
        .world_mut()
        .run_system_once(|spatial_query: SpatialQuery| {
            spatial_query.cast_ray(
                Vec3::new(6.0, 1.0, 0.0),
                Dir3::NEG_Y,
                1.0,
                true,
                &SpatialQueryFilter::default(),
            )
        })
        .expect("obstacle query should run")
        .expect("test room should contain the obstacle");
    assert!(
        (hit.distance - 0.3).abs() < 0.02,
        "obstacle top should be 0.6 m above the floor, hit distance was {}",
        hit.distance
    );
}

#[test]
fn player_cannot_walk_over_small_obstacle() {
    let mut app = prepare_movement_test(build_test_room());
    assert_obstacle_exists(&mut app);
    place_player(&mut app, Vec3::new(6.0, 2.0, 2.0), 0.0);
    press_forward(&mut app);
    for _ in 0..180 {
        app.update();
    }
    let position = read_player_translation(&mut app);
    assert!(
        position.z < 1.8,
        "player should approach the obstacle, got {position:?}"
    );
    assert!(
        position.z > 0.15,
        "player should be stopped by the obstacle, got {position:?}"
    );
}

#[test]
fn player_jumps_over_small_obstacle() {
    let mut app = prepare_movement_test(build_test_room());
    assert_obstacle_exists(&mut app);
    place_player(&mut app, Vec3::new(6.0, 2.0, 3.5), 0.0);
    press_forward(&mut app);
    send_key(&mut app, KeyCode::Backspace, ButtonState::Pressed);
    let mut rose_before_obstacle = false;
    let mut crossed_above_obstacle = false;
    let mut landed = false;
    for _ in 0..180 {
        app.update();
        let position = read_player_translation(&mut app);
        if position.z > 0.8 && position.y > 2.1 {
            rose_before_obstacle = true;
        }
        if position.z.abs() <= 0.15 && position.y >= 2.6 {
            crossed_above_obstacle = true;
        }
        if position.z < -0.15 && (position.y - 2.0).abs() < 0.1 {
            landed = true;
            break;
        }
    }
    assert!(rose_before_obstacle, "player should jump before reaching the obstacle");
    assert!(crossed_above_obstacle, "player should jump above the obstacle");
    assert!(landed, "player should land on the other side of the obstacle");
}
