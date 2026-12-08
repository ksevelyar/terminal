use avian3d::prelude::{
    ColliderConstructor, ColliderConstructorHierarchy, ColliderConstructorHierarchyReady, RigidBody,
};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::world_serialization::{WorldAssetRoot, WorldInstanceReady};

use super::entrance::UndergroundEntrance;
use super::moon::Moon;
use super::{Map, MapLoadingDependency, MapObject, ObjectSpawn, PlayerPosition, SpawnContext};

struct Tower;

pub(super) fn register_systems(app: &mut App) {
    app.add_observer(mark_tower_scene_ready)
        .add_observer(mark_tower_colliders_ready)
        .add_systems(
            PostUpdate,
            (spawn_underground_levels, finish_loading_tower)
                .chain()
                .after(TransformSystems::Propagate),
        );
}

#[derive(Component)]
struct TowerRoot;

#[derive(Component)]
struct TowerCollidersReady;

#[derive(Component)]
struct TowerLevelsSpawned;

#[derive(Component)]
struct TowerSceneReady;

pub(super) fn build_map() -> Map {
    let tower_base_position = Vec3::new(0.0, 0.0, -72.0);
    let viewpoints = vec![
        PlayerPosition {
            label: "tower",
            position: Vec3::new(70.374, 3.095, 3.826),
            look_at: Vec3::new(69.603, 3.336, 3.237),
        },
        PlayerPosition {
            label: "tower-entrance",
            position: Vec3::new(-13.069, 3.365, -47.221),
            look_at: Vec3::new(-12.610, 3.443, -48.106),
        },
        PlayerPosition {
            label: "dunes",
            position: Vec3::new(-14.755, 3.537, 37.628),
            look_at: Vec3::new(-15.352, 3.543, 38.430),
        },
        PlayerPosition {
            label: "stairwell",
            position: Vec3::new(18.937, 13.396, -73.338),
            look_at: Vec3::new(18.052, 13.757, -73.631),
        },
        PlayerPosition {
            label: "underground-entrance-1",
            position: Vec3::new(-15.223, -9.604, -69.282),
            look_at: Vec3::new(-15.970, -9.624, -68.617),
        },
    ];

    let moon_direction = Vec3::new(-0.859, 0.438, 0.265).normalize();
    let mut tower_transform = Transform::from_translation(tower_base_position);
    tower_transform.rotation = Quat::from_rotation_y(-28.0_f32.to_radians());
    let tower = Tower;
    let moon = Moon::create(moon_direction);
    Map {
        name: "intro",
        ambient: GlobalAmbientLight {
            color: Color::srgb(0.25, 0.34, 0.55),
            brightness: 15.0,
            ..default()
        },
        clear_color: ClearColor(Color::srgb(0.004, 0.009, 0.025)),
        fog_volume: None,
        viewpoints,
        enemies: Vec::new(),
        objects: vec![
            ObjectSpawn::new(tower_transform, tower),
            ObjectSpawn::new(Transform::from_translation(tower_base_position), moon),
        ],
    }
}

impl MapObject for Tower {
    fn spawn(&self, context: &mut SpawnContext, transform: Transform) {
        let tower_scene = context.asset_server.load("levels/intro/intro-tower.glb#Scene0");

        context.commands.spawn((
            WorldAssetRoot(tower_scene),
            ColliderConstructorHierarchy::new(ColliderConstructor::TrimeshFromMesh)
                .with_constructor_for_name("Door panel left", ColliderConstructor::ConvexHullFromMesh)
                .with_constructor_for_name("Door panel right", ColliderConstructor::ConvexHullFromMesh),
            RigidBody::Static,
            MapLoadingDependency,
            TowerRoot,
            Name::new("Intro tower"),
            transform,
        ));
    }
}

fn mark_tower_scene_ready(
    world_instance_ready: On<WorldInstanceReady>,
    tower_roots: Query<(), With<TowerRoot>>,
    mut commands: Commands,
) {
    if tower_roots.get(world_instance_ready.entity).is_ok() {
        commands.entity(world_instance_ready.entity).insert(TowerSceneReady);
    }
}

fn mark_tower_colliders_ready(
    event: On<ColliderConstructorHierarchyReady>,
    tower_roots: Query<(), With<TowerRoot>>,
    mut commands: Commands,
) {
    if tower_roots.get(event.entity).is_ok() {
        commands.entity(event.entity).insert(TowerCollidersReady);
    }
}

fn finish_loading_tower(
    roots: Query<Entity, (With<TowerLevelsSpawned>, With<TowerCollidersReady>)>,
    mut commands: Commands,
) {
    for root in &roots {
        commands
            .entity(root)
            .remove::<MapLoadingDependency>()
            .remove::<TowerRoot>()
            .remove::<TowerLevelsSpawned>()
            .remove::<TowerCollidersReady>();
    }
}

#[derive(SystemParam)]
struct SpawnUndergroundLevelsContext<'w, 's> {
    commands: Commands<'w, 's>,
    tower_roots: Query<'w, 's, Entity, With<TowerSceneReady>>,
    descendants: Query<'w, 's, &'static Children>,
    names: Query<'w, 's, &'static Name>,
    global_transforms: Query<'w, 's, &'static GlobalTransform>,
    asset_server: Res<'w, AssetServer>,
    meshes: ResMut<'w, Assets<Mesh>>,
    images: ResMut<'w, Assets<Image>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
}

fn spawn_underground_levels(mut context: SpawnUndergroundLevelsContext) {
    let mut spawn_context = SpawnContext::new(
        &mut context.commands,
        &context.asset_server,
        &mut context.meshes,
        &mut context.images,
        &mut context.materials,
    );
    for tower_root in &context.tower_roots {
        let entrance_asset_mapping = [
            ("Level -1", "levels/intro/2-corridors.glb"),
            ("Level -2", "levels/intro/entrance-to-underground-level.glb"),
            ("Level -3", "levels/intro/entrance-to-underground-level.glb"),
            ("Level -4", "levels/intro/entrance-to-underground-level.glb"),
        ];
        for (level_marker_name, entrance_asset_path) in entrance_asset_mapping {
            let level_marker =
                find_named_tower_descendant(tower_root, &context.descendants, &context.names, level_marker_name);
            let level_marker_transform = *context
                .global_transforms
                .get(level_marker)
                .expect("tower level marker should have a global transform");
            let entrance_root_name = format!("Entrance to {level_marker_name}");
            let entrance = UndergroundEntrance::new(entrance_root_name, entrance_asset_path);
            entrance.spawn(&mut spawn_context, level_marker_transform.compute_transform());
        }

        spawn_context
            .commands
            .entity(tower_root)
            .remove::<TowerSceneReady>()
            .insert(TowerLevelsSpawned);
    }
}

fn find_named_tower_descendant(
    tower_root: Entity,
    descendants: &Query<&Children>,
    names: &Query<&Name>,
    expected_name: &str,
) -> Entity {
    let mut entities_to_visit = descendants
        .get(tower_root)
        .map_or_default(|child_entities| child_entities.iter().collect::<Vec<_>>());
    while let Some(entity) = entities_to_visit.pop() {
        if let Ok(child_entities) = descendants.get(entity) {
            entities_to_visit.extend(child_entities.iter());
        }
        if names
            .get(entity)
            .is_ok_and(|entity_name| entity_name.as_str() == expected_name)
        {
            return entity;
        }
    }
    panic!("intro tower scene should contain a {expected_name} marker");
}
