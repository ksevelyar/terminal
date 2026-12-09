use bevy::prelude::*;
use bevy::world_serialization::WorldAssetRoot;

use super::{FogVolumeSettings, Map, MapObject, ObjectSpawn, PlayerPosition, SpawnContext};

struct ControlRoom;

impl MapObject for ControlRoom {
    fn spawn(&self, context: &mut SpawnContext, transform: Transform) {
        context.commands.spawn((
            WorldAssetRoot(context.asset_server.load("levels/test-room.glb#Scene0")),
            transform,
            Name::new("Control room"),
        ));
        context.commands.spawn((
            DirectionalLight {
                illuminance: 400.0,
                ..default()
            },
            Transform::from_xyz(1.0, 8.0, 2.0).looking_at(Vec3::ZERO, Vec3::Y),
            Name::new("Test room directional light"),
        ));
        context.commands.spawn((
            DirectionalLight {
                illuminance: 200.0,
                ..default()
            },
            Transform::from_xyz(-1.0, 8.0, -2.0).looking_at(Vec3::ZERO, Vec3::Y),
            Name::new("Test room fill light"),
        ));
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
            center: Vec3::new(0.0, 3.6, 0.0),
            size: Vec3::new(25.0, 7.0, 50.0),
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
        objects: vec![ObjectSpawn::new(Transform::IDENTITY, ControlRoom)],
    }
}
