use std::time::Duration;

use bevy::input::ButtonState;
use bevy::input::mouse::MouseButtonInput;
use bevy::prelude::*;
use terminal::app::build_test_app;
use terminal::maps::MapBuilder;
use terminal::shooting::{Gun, MUZZLE_FLASH_LIGHT_INTENSITY_BOUNDS, MUZZLE_FLASH_LIGHT_RANGE_BOUNDS, MuzzleFlash};

fn has_visible_gun_ancestor(app: &App, mut entity: Entity) -> bool {
    loop {
        let entity_reference = app.world().entity(entity);
        if entity_reference.contains::<Gun>() {
            return entity_reference
                .get::<Visibility>()
                .is_some_and(|visibility| *visibility != Visibility::Hidden);
        }
        let Some(parent) = entity_reference.get::<ChildOf>() else {
            return false;
        };
        entity = parent.parent();
    }
}

#[test]
fn firing_pistol_shows_muzzle_flash() {
    let map = MapBuilder::new("muzzle_flash")
        .with_floor(Vec3::new(60.0, 0.1, 60.0))
        .build();
    let mut app = build_test_app(map);
    let maximum_setup_updates = 10_000;
    let mut muzzle_flash = None;
    for _ in 0..maximum_setup_updates {
        app.update();
        if let Some(selected_muzzle_flash) = app
            .world_mut()
            .query_filtered::<(Entity, &ChildOf), With<MuzzleFlash>>()
            .iter(app.world())
            .find(|(_, parent)| has_visible_gun_ancestor(&app, parent.parent()))
        {
            muzzle_flash = Some(selected_muzzle_flash.0);
            break;
        }
        std::thread::yield_now();
    }
    let muzzle_flash = muzzle_flash.expect("player's revolver should have a muzzle flash");
    assert_eq!(app.world().get::<Visibility>(muzzle_flash), Some(&Visibility::Hidden));

    app.world_mut()
        .resource_mut::<Messages<MouseButtonInput>>()
        .write(MouseButtonInput {
            button: MouseButton::Left,
            state: ButtonState::Pressed,
            window: Entity::PLACEHOLDER,
        });
    app.update();
    assert_eq!(app.world().get::<Visibility>(muzzle_flash), Some(&Visibility::Visible));
    let muzzle_flash_light = app
        .world()
        .get::<PointLight>(muzzle_flash)
        .expect("muzzle flash should provide a light effect");
    assert!(MUZZLE_FLASH_LIGHT_INTENSITY_BOUNDS.contains(&muzzle_flash_light.intensity));
    assert!(MUZZLE_FLASH_LIGHT_RANGE_BOUNDS.contains(&muzzle_flash_light.range));

    app.world_mut()
        .resource_mut::<Messages<MouseButtonInput>>()
        .write(MouseButtonInput {
            button: MouseButton::Left,
            state: ButtonState::Released,
            window: Entity::PLACEHOLDER,
        });
    let shot_time = app.world().resource::<Time>().elapsed();
    while app
        .world()
        .resource::<Time>()
        .elapsed()
        .checked_sub(shot_time)
        .expect("elapsed time should not move backward")
        < Duration::from_millis(200)
    {
        app.update();
    }
    assert_eq!(app.world().get::<Visibility>(muzzle_flash), Some(&Visibility::Hidden));
}
