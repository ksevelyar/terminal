use avian3d::prelude::{
    ColliderConstructor, ColliderConstructorHierarchy, ColliderConstructorHierarchyReady, RigidBody,
};
use bevy::prelude::*;
use bevy::world_serialization::WorldAssetRoot;

use super::hanging_lamp::HangingLamp;
use super::{FogVolumeSettings, Map, MapLoadingDependency, MapObject, ObjectSpawn, PlayerPosition, SpawnContext};

#[derive(Component)]
struct ControlRoom;

pub(super) fn register_systems(app: &mut App) {
    app.add_observer(mark_control_room_colliders_ready);
}

impl MapObject for ControlRoom {
    fn spawn(&self, context: &mut SpawnContext, transform: Transform) {
        context.commands.spawn((
            WorldAssetRoot(context.asset_server.load("levels/test-room.glb#Scene0")),
            ColliderConstructorHierarchy::new(ColliderConstructor::ConvexHullFromMesh),
            RigidBody::Static,
            MapLoadingDependency,
            ControlRoom,
            transform,
            Name::new("Control room"),
        ));
    }
}

fn mark_control_room_colliders_ready(
    event: On<ColliderConstructorHierarchyReady>,
    rooms: Query<(), With<ControlRoom>>,
    mut commands: Commands,
) {
    if rooms.get(event.entity).is_ok() {
        commands.entity(event.entity).remove::<MapLoadingDependency>();
    }
}

pub(super) fn build_map() -> Map {
    let name = "test-room";
    let indirect_light_color = Color::srgb(0.45, 0.5, 0.58);
    let indirect_light_brightness = 50.0;
    Map {
        name,
        ambient: GlobalAmbientLight {
            color: indirect_light_color,
            brightness: indirect_light_brightness,
            ..default()
        },
        clear_color: ClearColor(Color::srgb(0.05, 0.05, 0.05)),
        fog_volume: Some(FogVolumeSettings {
            center: Vec3::new(0.0, 3.0, 0.0),
            size: Vec3::new(25.0, 6.0, 19.0),
            color: Color::srgb(0.32, 0.4, 0.5),
            density: 0.002,
            absorption: 0.15,
            scattering: 0.45,
            scattering_asymmetry: 0.7,
        }),
        viewpoints: vec![
            PlayerPosition {
                label: "control-room-entrance",
                position: Vec3::new(10.0, 1.9, 7.0),
                look_at: Vec3::new(-6.0, 2.0, -2.0),
            },
            PlayerPosition {
                label: "control-room-north",
                position: Vec3::new(-8.0, 1.9, -7.0),
                look_at: Vec3::new(0.0, 2.0, 0.0),
            },
        ],
        enemies: vec![],
        objects: build_control_room_objects(),
    }
}

fn build_control_room_objects() -> Vec<ObjectSpawn> {
    std::iter::once(ObjectSpawn::new(Transform::IDENTITY, ControlRoom))
        .chain(build_hanging_lamps())
        .collect()
}

fn build_hanging_lamps() -> [ObjectSpawn; 4] {
    let lamp_pivot_height = 5.85;
    let lamp_wire_length = 2.2;
    [(-6.0, -4.5), (6.0, -4.5), (-6.0, 4.5), (6.0, 4.5)].map(|(x_position, z_position)| {
        ObjectSpawn::new(
            Transform::from_translation(Vec3::new(x_position, lamp_pivot_height, z_position)),
            HangingLamp {
                wire_length: lamp_wire_length,
            },
        )
    })
}
