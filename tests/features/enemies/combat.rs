use super::super::support;
use super::support::{find_enemy_animator, find_ragdoll_body, simulate_enemy_near_player};
use avian3d::prelude::*;
use bevy::prelude::*;
use terminal::enemies::{Dying, EnemyBehavior, EnemyKind};
use terminal::health::Health;
use terminal::player::{Player, PlayerCamera, PlayerDead};
use terminal::ragdoll::{OwnedByCharacter, RagdollBodyPart};
use terminal::shooting::Weapon;
use terminal::state::GameState;

fn get_current_game_state(app: &mut App) -> GameState {
    app.world().resource::<State<GameState>>().get().clone()
}
fn find_dropped_weapon(app: &mut App, enemy: Entity) -> Entity {
    app.world_mut()
        .query_filtered::<(Entity, &OwnedByCharacter), With<Weapon>>()
        .iter(app.world())
        .find(|(_, owner)| owner.get_owner() == enemy)
        .map_or_else(
            || panic!("enemy {enemy:?} should drop its weapon"),
            |(entity, _)| entity,
        )
}

fn count_playing_animations(app: &mut App, animator: Entity) -> usize {
    app.world()
        .get::<AnimationPlayer>(animator)
        .expect("animator should keep its animation player")
        .playing_animations()
        .count()
}

fn assert_animator_stays_stopped(app: &mut App, animator: Entity) {
    let settle_updates = 512;
    for _ in 0..settle_updates {
        app.update();
    }
    let playing_count = count_playing_animations(app, animator);
    assert_eq!(playing_count, 0, "killed enemy animator should not resume animations");
}

fn assert_death(app: &mut App, enemy: Entity) {
    for _ in 0..32 {
        app.update();
    }
    assert!(
        app.world().entity(enemy).contains::<Dying>(),
        "killed enemy should carry the dying marker"
    );
    let animator = find_enemy_animator(app, enemy);
    assert_animator_stays_stopped(app, animator);
    let weapon = find_dropped_weapon(app, enemy);
    assert!(
        app.world()
            .get::<RigidBody>(weapon)
            .is_some_and(|body| *body == RigidBody::Dynamic),
        "dropped weapon should become a dynamic rigid body"
    );
    assert!(
        app.world().get::<ChildOf>(weapon).is_none(),
        "dropped weapon should be detached from the hand"
    );
}

fn killed_enemy_drops_weapon(kind: EnemyKind) {
    let (mut app, enemy) = simulate_enemy_near_player(kind, EnemyBehavior::Patrol, 160, Vec3::new(5.0, 0.05, 0.0));
    let hit_body = find_ragdoll_body(&mut app, enemy, RagdollBodyPart::Head);

    support::shoot_entity(&mut app, hit_body);
    assert_death(&mut app, enemy);
}

fn killed_enemy_stops_attacking_animation(kind: EnemyKind) {
    let (mut app, enemy) = simulate_enemy_near_player(kind, EnemyBehavior::Engaged, 160, Vec3::new(5.0, 0.05, 0.0));
    let animator = find_enemy_animator(&mut app, enemy);
    assert!(
        count_playing_animations(&mut app, animator) > 0,
        "alive enemy animator should play an animation"
    );
    let hit_body = find_ragdoll_body(&mut app, enemy, RagdollBodyPart::Head);

    support::shoot_entity(&mut app, hit_body);
    assert_death(&mut app, enemy);
}

#[test]
fn player_damages_fighter_on_first_hit_and_kills_on_second() {
    let (mut app, enemy) = simulate_enemy_near_player(
        EnemyKind::Fighter,
        EnemyBehavior::Patrol,
        160,
        Vec3::new(5.0, 0.05, 0.0),
    );
    let hit_body = find_ragdoll_body(&mut app, enemy, RagdollBodyPart::Head);
    let revolver_damage = 40.0;
    let fighter_starting_health = 40.0;
    let one_hit_survivable_health = fighter_starting_health + revolver_damage;
    app.world_mut()
        .entity_mut(enemy)
        .insert(Health::new(one_hit_survivable_health));

    support::shoot_entity(&mut app, hit_body);
    for _ in 0..32 {
        app.update();
    }
    let health_after_first_hit = app
        .world()
        .get::<Health>(enemy)
        .expect("shot enemy should keep its health")
        .get_current();
    assert_eq!(health_after_first_hit, one_hit_survivable_health - revolver_damage);
    assert!(!app.world().entity(enemy).contains::<Dying>());

    support::shoot_entity(&mut app, hit_body);
    assert_death(&mut app, enemy);
}

#[test]
fn fighter_damages_player_on_first_hit_and_kills_on_second() {
    let (mut app, _) = simulate_enemy_near_player(
        EnemyKind::Fighter,
        EnemyBehavior::Engaged,
        16,
        Vec3::new(1.0, 0.05, 0.0),
    );
    let player_entity = app
        .world_mut()
        .query_filtered::<Entity, With<Player>>()
        .single(app.world())
        .expect("one player should spawn");
    let katana_damage = 20.0;
    let survivable_health = katana_damage + 10.0;
    app.world_mut()
        .entity_mut(player_entity)
        .insert(Health::new(survivable_health));

    wait_first_melee_hit(&mut app, survivable_health);
    let health_after_first_hit = get_player_health(&mut app);
    assert!(health_after_first_hit > 0.0);
    assert_eq!(health_after_first_hit, survivable_health - katana_damage);
    assert!(app.world().get::<PlayerDead>(player_entity).is_none());

    wait_player_death(&mut app);
    assert_eq!(get_player_health(&mut app), 0.0);
    assert_eq!(get_current_game_state(&mut app), GameState::GameOver);
}

fn wait_first_melee_hit(app: &mut App, starting_health: f32) {
    let melee_hit_updates = 10_000;
    for _ in 0..melee_hit_updates {
        app.update();
        let current_health = get_player_health(app);
        if current_health < starting_health {
            return;
        }
    }
    panic!("fighter should damage the player within {melee_hit_updates} updates");
}

#[test]
fn killed_fighter_drops_weapon() {
    killed_enemy_drops_weapon(EnemyKind::Fighter);
}

#[test]
fn killed_gunner_drops_weapon() {
    killed_enemy_drops_weapon(EnemyKind::Gunner);
}

#[test]
fn killed_fighter_stops_attacking_animation() {
    killed_enemy_stops_attacking_animation(EnemyKind::Fighter);
}

#[test]
fn killed_gunner_stops_attacking_animation() {
    killed_enemy_stops_attacking_animation(EnemyKind::Gunner);
}

#[test]
fn fighter_killed_while_running_keeps_its_momentum() {
    let fighter_run_speed = 3.0;
    let minimum_kept_run_speed = fighter_run_speed / 2.0;
    let far_player_position = Vec3::new(12.0, 0.05, 0.0);
    let (mut app, enemy) =
        simulate_enemy_near_player(EnemyKind::Fighter, EnemyBehavior::Engaged, 16, far_player_position);
    let pelvis = find_ragdoll_body(&mut app, enemy, RagdollBodyPart::Pelvis);
    let hit_body = find_ragdoll_body(&mut app, enemy, RagdollBodyPart::Head);

    let run_direction = (far_player_position - Vec3::new(0.0, 0.05, 0.0)).normalize();
    let running_velocity = app
        .world()
        .get::<LinearVelocity>(enemy)
        .expect("running fighter should have linear velocity")
        .0;
    let velocity_tolerance = 0.01;
    let forward_run_speed = running_velocity.dot(run_direction);
    assert!(
        forward_run_speed >= fighter_run_speed - velocity_tolerance,
        "fighter should run at {fighter_run_speed} toward the player right after spawning, got {forward_run_speed}"
    );
    support::shoot_entity(&mut app, hit_body);
    let pelvis_velocity = wait_for_ragdoll_activation_velocity(&mut app, pelvis);
    let forward_run_momentum = pelvis_velocity.dot(run_direction);
    assert!(
        forward_run_momentum >= minimum_kept_run_speed,
        "running fighter ragdoll pelvis should keep at least {minimum_kept_run_speed} of the run momentum of {fighter_run_speed}, got forward component {forward_run_momentum:.3} from velocity {pelvis_velocity}"
    );
}

fn wait_for_ragdoll_activation_velocity(app: &mut App, body: Entity) -> Vec3 {
    let settle_updates = 64;
    for _ in 0..settle_updates {
        app.update();
        let is_active = app.world().get::<RigidBodyDisabled>(body).is_none();
        if is_active && let Some(velocity) = app.world().get::<LinearVelocity>(body) {
            return velocity.0;
        }
    }
    panic!("ragdoll body {body:?} should activate with a velocity");
}

#[test]
fn head_shot_kills_fighter() {
    let (mut app, enemy) =
        simulate_enemy_near_player(EnemyKind::Fighter, EnemyBehavior::Patrol, 42, Vec3::new(5.0, 0.05, 0.0));
    let hit_body = find_ragdoll_body(&mut app, enemy, RagdollBodyPart::Head);

    support::shoot_and_assert_kick_speed(&mut app, hit_body, 2.9);
    let settling_duration = 10.0;
    support::assert_settles(&mut app, hit_body, settling_duration);
}

#[test]
fn head_shot_kills_gunner() {
    let (mut app, enemy) =
        simulate_enemy_near_player(EnemyKind::Gunner, EnemyBehavior::Patrol, 0, Vec3::new(5.0, 0.05, 0.0));
    let hit_body = find_ragdoll_body(&mut app, enemy, RagdollBodyPart::Head);

    support::shoot_and_assert_kick_speed(&mut app, hit_body, 2.9);
    let settling_duration = 10.0;
    support::assert_settles(&mut app, hit_body, settling_duration);
}

#[test]
fn hand_shot_kills_fighter() {
    let (mut app, enemy) = simulate_enemy_near_player(
        EnemyKind::Fighter,
        EnemyBehavior::Patrol,
        160,
        Vec3::new(5.0, 0.05, 0.0),
    );
    let hit_body = find_ragdoll_body(&mut app, enemy, RagdollBodyPart::HandRight);

    support::shoot_and_assert_kick_speed(&mut app, hit_body, 2.9);
    let settling_duration = 10.0;
    support::assert_settles(&mut app, hit_body, settling_duration);
}

#[test]
fn hand_shot_kills_gunner() {
    let (mut app, enemy) =
        simulate_enemy_near_player(EnemyKind::Gunner, EnemyBehavior::Patrol, 0, Vec3::new(5.0, 0.05, 0.0));
    app.insert_resource(SubstepCount(30));
    let hit_body = find_ragdoll_body(&mut app, enemy, RagdollBodyPart::HandRight);

    support::shoot_and_assert_kick_speed(&mut app, hit_body, 2.9);
    let settling_duration = 10.0;
    support::assert_settles(&mut app, hit_body, settling_duration);
}

fn find_player_ragdoll_body(app: &mut App, part: RagdollBodyPart) -> Entity {
    let player_entity = app
        .world_mut()
        .query_filtered::<Entity, With<Player>>()
        .single(app.world())
        .expect("one player should spawn");
    let player_children = app
        .world()
        .get::<Children>(player_entity)
        .expect("player should have children")
        .iter()
        .collect::<Vec<_>>();
    app.world_mut()
        .query_filtered::<(Entity, &OwnedByCharacter, &RagdollBodyPart), ()>()
        .iter(app.world())
        .find(|(_, owner, body_part)| player_children.contains(&owner.get_owner()) && **body_part == part)
        .map_or_else(
            || panic!("player should have a ragdoll body for {part:?}"),
            |(entity, _, _)| entity,
        )
}

fn get_player_health(app: &mut App) -> f32 {
    app.world_mut()
        .query_filtered::<&Health, With<Player>>()
        .single(app.world())
        .expect("player should carry health")
        .get_current()
}

fn get_camera_height(app: &mut App) -> f32 {
    app.world_mut()
        .query_filtered::<&GlobalTransform, With<PlayerCamera>>()
        .single(app.world())
        .expect("player camera should exist")
        .translation()
        .y
}

fn get_head_body_height(app: &mut App, head_body: Entity) -> f32 {
    app.world().get::<Position>(head_body).expect("head body position").0.y
}

fn wait_player_death(app: &mut App) {
    let death_updates = 10_000;
    for _ in 0..death_updates {
        app.update();
        if get_current_game_state(app) == GameState::GameOver {
            return;
        }
    }
    panic!("player should die within {death_updates} updates");
}

fn assert_camera_follows_fallen_head(app: &mut App, head_body: Entity) {
    let settle_updates = 256;
    for _ in 0..settle_updates {
        if get_camera_height(app) < 1.8 {
            break;
        }
        app.update();
    }
    let standing_eye_height = 1.8;
    let camera_height = get_camera_height(app);
    let head_body_height = get_head_body_height(app, head_body);
    let camera_head_height_difference = (camera_height - head_body_height).abs();
    assert!(
        camera_height < standing_eye_height,
        "camera should fall below the standing eye height {standing_eye_height}, got {camera_height}"
    );
    assert!(
        camera_head_height_difference <= 0.5,
        "camera should stay near the fallen head body, got camera {camera_height} vs head {head_body_height}"
    );
}

#[test]
fn gunner_shot_kills_player_and_camera_falls_to_head() {
    let (mut app, _) =
        simulate_enemy_near_player(EnemyKind::Gunner, EnemyBehavior::Engaged, 16, Vec3::new(6.0, 0.05, 0.0));
    let head_body = find_player_ragdoll_body(&mut app, RagdollBodyPart::Head);

    wait_player_death(&mut app);

    assert!(
        get_player_health(&mut app) <= 0.0,
        "dead player should have no health left"
    );
    assert!(
        app.world().get::<RigidBodyDisabled>(head_body).is_none(),
        "player head ragdoll body should activate on death"
    );
    assert_camera_follows_fallen_head(&mut app, head_body);
    assert_eq!(get_current_game_state(&mut app), GameState::GameOver);
}

#[test]
fn fighter_melee_kills_player_and_camera_falls_to_head() {
    let (mut app, _) = simulate_enemy_near_player(
        EnemyKind::Fighter,
        EnemyBehavior::Engaged,
        16,
        Vec3::new(1.0, 0.05, 0.0),
    );
    let initial_health = get_player_health(&mut app);
    let head_body = find_player_ragdoll_body(&mut app, RagdollBodyPart::Head);

    wait_player_death(&mut app);

    let health_after_death = get_player_health(&mut app);
    assert!(
        health_after_death < initial_health,
        "fighter melee should have damaged the player before death, got {health_after_death} from {initial_health}"
    );
    assert!(
        app.world().get::<RigidBodyDisabled>(head_body).is_none(),
        "player head ragdoll body should activate on death"
    );
    assert_camera_follows_fallen_head(&mut app, head_body);
    assert_eq!(get_current_game_state(&mut app), GameState::GameOver);
}
