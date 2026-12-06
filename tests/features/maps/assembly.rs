use bevy::prelude::*;
use terminal::app::build_test_app;
use terminal::maps::build_intro;

const ENTRANCE_ALIGNMENT_TOLERANCE: f32 = 0.01;

#[test]
fn underground_levels_align_with_tower() {
    let mut app = build_test_app(build_intro());
    let tower_root = find_named_entity(&mut app, "Intro tower");

    for level_number in 1..=4 {
        let level_marker_name = format!("Level -{level_number}");
        let entrance_root_name = format!("Entrance to Level -{level_number}");
        let level_marker = find_named_descendant(&mut app, tower_root, &level_marker_name);
        let entrance_root = find_named_entity(&mut app, &entrance_root_name);
        let entrance_connector = find_named_descendant(&mut app, entrance_root, "Entrance connector");
        let level_marker_transform = *app
            .world()
            .get::<GlobalTransform>(level_marker)
            .expect("tower level marker should have a global transform");
        let entrance_connector_transform = *app
            .world()
            .get::<GlobalTransform>(entrance_connector)
            .expect("entrance connector should have a global transform");
        let (level_marker_scale, level_marker_rotation, level_marker_position) =
            level_marker_transform.to_scale_rotation_translation();
        let (entrance_connector_scale, entrance_connector_rotation, entrance_connector_position) =
            entrance_connector_transform.to_scale_rotation_translation();

        assert!(
            level_marker_position.distance(entrance_connector_position) <= ENTRANCE_ALIGNMENT_TOLERANCE,
            "{entrance_root_name} connector position should match {level_marker_name}"
        );
        assert!(
            level_marker_rotation.angle_between(entrance_connector_rotation) <= ENTRANCE_ALIGNMENT_TOLERANCE,
            "{entrance_root_name} connector rotation should match {level_marker_name}"
        );
        assert!(
            level_marker_scale.distance(entrance_connector_scale) <= ENTRANCE_ALIGNMENT_TOLERANCE,
            "{entrance_root_name} connector scale should match {level_marker_name}"
        );
    }
}

fn find_named_entity(app: &mut App, expected_name: &str) -> Entity {
    app.world_mut()
        .query::<(Entity, &Name)>()
        .iter(app.world())
        .find(|(_, name)| name.as_str() == expected_name)
        .map_or_else(
            || panic!("entity named {expected_name} should exist"),
            |(entity, _)| entity,
        )
}

fn find_named_descendant(app: &mut App, root: Entity, expected_name: &str) -> Entity {
    find_named_descendant_or_none(app, root, expected_name)
        .unwrap_or_else(|| panic!("descendant named {expected_name} should exist under {root:?}"))
}

fn find_named_descendant_or_none(app: &mut App, root: Entity, expected_name: &str) -> Option<Entity> {
    let world = app.world_mut();
    let mut entities_to_visit = world
        .get::<Children>(root)
        .map_or_else(Vec::new, |children| children.iter().collect::<Vec<_>>());

    while let Some(entity) = entities_to_visit.pop() {
        if world
            .get::<Name>(entity)
            .is_some_and(|name| name.as_str() == expected_name)
        {
            return Some(entity);
        }
        if let Some(children) = world.get::<Children>(entity) {
            entities_to_visit.extend(children.iter());
        }
    }

    None
}
