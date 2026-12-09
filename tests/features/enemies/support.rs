use super::super::support::FIXED_TIMESTEP_SECONDS;
use avian3d::prelude::*;
use bevy::prelude::*;
use std::time::Duration;
use terminal::app::build_test_app;
use terminal::enemies::{Enemy, EnemyBehavior, EnemyKind};
use terminal::maps::{Map, MapBuilder};
use terminal::ragdoll::{OwnedByCharacter, RagdollBodyPart};
use terminal::state::GameState;

fn assert_enemy_ragdoll_is_inert(app: &mut App, enemy: Entity) {
    let minimum_ragdoll_bodies = 19;
    let enemy_ragdoll_bodies: Vec<_> = app
        .world_mut()
        .query::<(&RagdollBodyPart, &OwnedByCharacter, Has<RigidBodyDisabled>)>()
        .iter(app.world())
        .filter(|(_, owner, _)| owner.get_owner() == enemy)
        .map(|(_, _, disabled)| disabled)
        .collect();
    let body_count = enemy_ragdoll_bodies.len();
    assert!(
        body_count >= minimum_ragdoll_bodies,
        "alive enemy should have at least {minimum_ragdoll_bodies} ragdoll bodies, got {body_count}"
    );
    let inert_body_count = enemy_ragdoll_bodies.iter().filter(|disabled| **disabled).count();
    assert_eq!(inert_body_count, body_count);
    let mut spherical_joints = app
        .world_mut()
        .query_filtered::<&OwnedByCharacter, With<SphericalJoint>>();
    let mut revolute_joints = app
        .world_mut()
        .query_filtered::<&OwnedByCharacter, With<RevoluteJoint>>();
    let active_joint_count = spherical_joints
        .iter(app.world())
        .filter(|owner| owner.get_owner() == enemy)
        .count()
        + revolute_joints
            .iter(app.world())
            .filter(|owner| owner.get_owner() == enemy)
            .count();
    assert_eq!(active_joint_count, 0, "alive enemy should not have active joints");
}

fn build_map(player_position: Vec3, kind: EnemyKind, initial_behavior: EnemyBehavior) -> Map {
    let floor_size = Vec3::new(60.0, 0.1, 60.0);
    MapBuilder::new("enemies")
        .with_player_position(player_position, player_position + Vec3::NEG_Z)
        .with_floor(floor_size)
        .with_enemy(
            vec![Vec3::new(0.0, 0.05, 0.0)],
            Vec3::new(0.0, 0.05, 0.0) + Vec3::NEG_Z,
            kind,
            initial_behavior,
        )
        .build()
}

pub(super) fn find_enemy_by_name(app: &mut App, enemy_name: &str) -> Entity {
    app.world_mut()
        .query_filtered::<(Entity, &Name), With<Enemy>>()
        .iter(app.world())
        .find(|(_, name)| name.as_str() == enemy_name)
        .map_or_else(
            || panic!("enemy {enemy_name} should spawn with the map"),
            |(entity, _)| entity,
        )
}

pub(super) fn simulate_enemy_near_player(
    kind: EnemyKind,
    initial_behavior: EnemyBehavior,
    walking_updates: usize,
    player_position: Vec3,
) -> (App, Entity) {
    let fixed_timestep = Duration::from_secs_f64(FIXED_TIMESTEP_SECONDS);
    let mut app = build_test_app(build_map(player_position, kind, initial_behavior));
    app.insert_resource(Time::<Fixed>::from_duration(fixed_timestep));
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::Paused);
    app.update();
    let enemy_name = match kind {
        EnemyKind::Fighter => "Fighter 1",
        EnemyKind::Gunner => "Gunner 1",
    };
    let enemy = find_enemy_by_name(&mut app, enemy_name);
    assert_enemy_ragdoll_is_inert(&mut app, enemy);
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::Playing);
    for _ in 0..walking_updates {
        app.update();
    }
    (app, enemy)
}

pub(super) fn find_enemy_animator(app: &mut App, enemy: Entity) -> Entity {
    let animation_players: Vec<_> = app
        .world_mut()
        .query_filtered::<Entity, With<AnimationPlayer>>()
        .iter(app.world())
        .collect();
    animation_players
        .into_iter()
        .find(|animator| is_descendant_of(app, *animator, enemy))
        .unwrap_or_else(|| panic!("enemy {enemy:?} should have an animation player"))
}

pub(super) fn is_descendant_of(app: &App, candidate: Entity, ancestor: Entity) -> bool {
    let mut current = candidate;
    while let Some(parent) = app.world().get::<ChildOf>(current).map(ChildOf::parent) {
        if parent == ancestor {
            return true;
        }
        current = parent;
    }
    false
}

pub(super) fn find_ragdoll_body(app: &mut App, enemy: Entity, part: RagdollBodyPart) -> Entity {
    app.world_mut()
        .query_filtered::<(Entity, &OwnedByCharacter, &RagdollBodyPart), ()>()
        .iter(app.world())
        .find(|(_, owner, body_part)| owner.get_owner() == enemy && **body_part == part)
        .map_or_else(|| panic!("ragdoll should have {part:?}"), |(entity, _, _)| entity)
}
