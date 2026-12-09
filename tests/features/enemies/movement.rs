use super::super::support::{TEST_ROOM_STEP_HEIGHT, prepare_movement_test};
use super::support::find_enemy_by_name;
use bevy::prelude::*;
use terminal::enemies::{AnimationState, EnemyActivity, EnemyBehavior, EnemyKind};
use terminal::maps::{MapBuilder, build_test_room};
use terminal::player::Player;

const PURSUIT_UPDATES: usize = 2048;
const FIGHTER_START_POSITION: Vec3 = Vec3::new(-4.0, 0.1, -7.15);
const PLAYER_START_POSITION: Vec3 = Vec3::new(4.0, 2.0, -7.15);
const STAIR_PLAYER_WAITING_POSITION: Vec3 = Vec3::new(0.0, 2.0, -11.0);
const STAIR_FIGHTER_START_POSITION: Vec3 = Vec3::new(0.0, 0.1, 9.0);
const FIGHTER_REACH: f32 = 2.5;
const REACH_MARGIN: f32 = 0.5;
const MINIMUM_PROGRESS: f32 = 0.5;
const STAIR_CROSSING_POSITION: f32 = -2.5;

#[test]
fn fighter_walks_over_staircase_to_reach_player() {
    let map = MapBuilder::from(build_test_room())
        .with_player_position(STAIR_PLAYER_WAITING_POSITION, STAIR_FIGHTER_START_POSITION)
        .with_enemy(
            vec![STAIR_FIGHTER_START_POSITION],
            STAIR_PLAYER_WAITING_POSITION,
            EnemyKind::Fighter,
            EnemyBehavior::Engaged,
        )
        .build();
    let mut app = prepare_movement_test(map);
    let enemy = find_enemy_by_name(&mut app, "Fighter 1");

    let mut activities = app.world_mut().query::<&EnemyActivity>();
    let mut attacking_observed = false;
    let mut highest_platform_position: Option<Vec3> = None;
    for _ in 0..PURSUIT_UPDATES {
        app.update();
        let position = app
            .world()
            .get::<Transform>(enemy)
            .expect("fighter should exist")
            .translation;
        if position.z.abs() <= 2.5 && highest_platform_position.is_none_or(|highest| position.y > highest.y) {
            highest_platform_position = Some(position);
        }
        if let Ok(activity) = activities.get(app.world(), enemy)
            && activity.state == AnimationState::Attacking
        {
            attacking_observed = true;
        }
    }

    let translation = app
        .world()
        .get::<Transform>(enemy)
        .expect("fighter should exist")
        .translation;
    let distance_to_player = (translation
        - app
            .world_mut()
            .query_filtered::<&Transform, With<Player>>()
            .single(app.world())
            .expect("one player should spawn")
            .translation)
        .xz()
        .length();
    assert!(
        highest_platform_position.is_some_and(|position| position.y >= 18.0 * TEST_ROOM_STEP_HEIGHT),
        "fighter never reached the staircase platform; highest position alongside it: {highest_platform_position:?}"
    );
    assert!(
        translation.z < STAIR_CROSSING_POSITION,
        "fighter never crossed the staircase apex, ended at {translation:?}"
    );
    assert!(
        distance_to_player <= FIGHTER_REACH + REACH_MARGIN,
        "fighter stopped {distance_to_player} away from the player at {translation:?}"
    );
    assert!(attacking_observed, "fighter never started attacking the player");
}

#[test]
fn fighter_walks_around_staircase_to_reach_player() {
    let map = MapBuilder::from(build_test_room())
        .with_player_position(PLAYER_START_POSITION, FIGHTER_START_POSITION)
        .with_enemy(
            vec![FIGHTER_START_POSITION],
            PLAYER_START_POSITION,
            EnemyKind::Fighter,
            EnemyBehavior::Engaged,
        )
        .build();
    let mut app = prepare_movement_test(map);
    let enemy = find_enemy_by_name(&mut app, "Fighter 1");

    let mut activities = app.world_mut().query::<&EnemyActivity>();
    let mut attacking_observed = false;
    let mut crossed_around_staircase = false;
    for _ in 0..PURSUIT_UPDATES {
        app.update();
        let position = app
            .world()
            .get::<Transform>(enemy)
            .expect("fighter should exist")
            .translation;
        assert!(position.y < 0.35, "fighter should stay near the floor: {position:?}");
        if position.x.abs() <= 1.5 && position.z.abs() > 7.26 {
            crossed_around_staircase = true;
        }
        if let Ok(activity) = activities.get(app.world(), enemy)
            && activity.state == AnimationState::Attacking
        {
            attacking_observed = true;
        }
    }

    let translation = app
        .world()
        .get::<Transform>(enemy)
        .expect("fighter transform should exist")
        .translation;
    assert!(
        translation.x - FIGHTER_START_POSITION.x > MINIMUM_PROGRESS,
        "fighter never left its start position, ended at {translation:?}"
    );
    assert!(
        translation.x > 1.5,
        "fighter never got past the staircase, stuck at {translation:?}"
    );
    assert!(crossed_around_staircase, "fighter should go around the staircase");
    let distance_to_player = (translation
        - app
            .world_mut()
            .query_filtered::<&Transform, With<Player>>()
            .single(app.world())
            .expect("one player should spawn")
            .translation)
        .xz()
        .length();
    assert!(
        distance_to_player <= FIGHTER_REACH + REACH_MARGIN,
        "fighter stopped {distance_to_player} away from the player at {translation:?}"
    );
    assert!(attacking_observed, "fighter never started attacking the player");
}
