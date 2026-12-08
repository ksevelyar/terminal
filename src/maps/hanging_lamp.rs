use avian3d::prelude::*;
use bevy::camera::primitives::Aabb;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::transform::TransformSystems;
use bevy::world_serialization::WorldInstanceReady;

use super::MapLoadingDependency;
use crate::ragdoll::{OBJECTS_GROUP, WORLD_GROUP};

#[derive(Component)]
struct LampPending;

#[derive(Component)]
struct CableVisual {
    root: Entity,
    anchor: Entity,
    links: Vec<Entity>,
    shade: Entity,
    shade_attachment: Vec3,
    segments: Vec<Entity>,
    mesh_length: f32,
}

pub(super) fn register_systems(app: &mut App) {
    app.add_observer(mark_authored_lamps)
        .add_systems(PostUpdate, setup_lamps.after(TransformSystems::Propagate))
        .add_systems(PostUpdate, update_cable_visuals.after(TransformSystems::Propagate));
}

fn mark_authored_lamps(
    event: On<WorldInstanceReady>,
    children: Query<&Children>,
    names: Query<&Name>,
    mut commands: Commands,
) {
    for entity in children.iter_descendants(event.entity) {
        if names.get(entity).is_ok_and(|name| name.as_str() == "Hanging lamp") {
            commands.entity(entity).insert((LampPending, MapLoadingDependency));
        }
    }
}

#[derive(SystemParam)]
struct SetupLamps<'w, 's> {
    lamps: Query<'w, 's, Entity, With<LampPending>>,
    children: Query<'w, 's, &'static Children>,
    names: Query<'w, 's, &'static Name>,
    globals: Query<'w, 's, &'static GlobalTransform>,
    meshes: Query<
        'w,
        's,
        (
            &'static Mesh3d,
            Option<&'static MeshMaterial3d<StandardMaterial>>,
            &'static Aabb,
        ),
    >,
    commands: Commands<'w, 's>,
}

fn find_part(root: Entity, children: &Query<&Children>, names: &Query<&Name>, expected: &str) -> Entity {
    children
        .iter_descendants(root)
        .find(|entity| names.get(*entity).is_ok_and(|name| name.as_str() == expected))
        .unwrap_or_else(|| panic!("hanging lamp should contain {expected}"))
}

fn setup_lamps(mut context: SetupLamps) {
    for root in &context.lamps {
        let top = find_part(root, &context.children, &context.names, "Cable top");
        let bottom = find_part(root, &context.children, &context.names, "Cable bottom");
        let shade = find_part(root, &context.children, &context.names, "Lamp shade");
        let cable = find_part(root, &context.children, &context.names, "Lamp | cable");
        let mesh_entity = context
            .children
            .iter_descendants(cable)
            .find(|entity| context.meshes.contains(*entity))
            .expect("authored cable should have a mesh");
        let (mesh, material, aabb) = context.meshes.get(mesh_entity).expect("authored cable mesh");
        let mesh = mesh.clone();
        let material = material.cloned();
        let mesh_length = aabb.half_extents.y * 2.0;
        let root_transform = context.globals.get(root).expect("lamp root transform");
        let root_inverse = root_transform.affine().inverse();
        let top_world = context.globals.get(top).expect("cable top transform").translation();
        let bottom_world = context
            .globals
            .get(bottom)
            .expect("cable bottom transform")
            .translation();
        let length = top_world.distance(bottom_world);
        let link_count = (length * 10.0).round() as usize;
        let link_length = length / link_count as f32;
        let shade_global = context.globals.get(shade).expect("shade transform");
        let shade_attachment = shade_global.affine().inverse().transform_point3(bottom_world);

        context.commands.entity(cable).insert(Visibility::Hidden);
        context.commands.entity(shade).insert((
            RigidBody::Dynamic,
            Collider::cylinder(0.3, 0.1),
            Mass(16.0),
            LinearDamping(0.09),
            AngularDamping(1.0),
            CollisionLayers::new(OBJECTS_GROUP, WORLD_GROUP),
        ));
        let anchor = context
            .commands
            .spawn((
                Name::new("Lamp pivot"),
                RigidBody::Static,
                Transform::from_translation(root_inverse.transform_point3(top_world)),
                ChildOf(root),
            ))
            .id();
        let mut previous = anchor;
        let mut links = Vec::with_capacity(link_count);
        for index in 0..link_count {
            let fraction = (index as f32 + 0.5) / link_count as f32;
            let position = root_inverse.transform_point3(top_world.lerp(bottom_world, fraction));
            let body = context
                .commands
                .spawn((
                    Name::new(format!("Lamp cable link {index}")),
                    RigidBody::Dynamic,
                    Transform::from_translation(position),
                    Collider::sphere(link_length * 0.51),
                    CollisionLayers::new(OBJECTS_GROUP, WORLD_GROUP),
                    Mass(link_length * 2.5),
                    LinearDamping(0.3),
                    AngularDamping(32.0),
                    ChildOf(root),
                ))
                .id();
            let distance = if index == 0 { link_length * 0.5 } else { link_length };
            context.commands.spawn((
                DistanceJoint::new(previous, body).with_limits(distance, distance),
                JointCollisionDisabled,
                ChildOf(root),
            ));
            links.push(body);
            previous = body;
        }
        context.commands.spawn((
            DistanceJoint::new(previous, shade)
                .with_local_anchor2(shade_attachment)
                .with_limits(link_length * 0.5, link_length * 0.5),
            JointCollisionDisabled,
            ChildOf(root),
        ));
        let segments = spawn_cable_segments(&mut context.commands, root, &mesh, material.as_ref(), links.len());
        context
            .commands
            .entity(root)
            .insert(CableVisual {
                root,
                anchor,
                links,
                shade,
                shade_attachment,
                segments,
                mesh_length,
            })
            .remove::<(LampPending, MapLoadingDependency)>();
    }
}

fn spawn_cable_segments(
    commands: &mut Commands,
    root: Entity,
    mesh: &Mesh3d,
    material: Option<&MeshMaterial3d<StandardMaterial>>,
    link_count: usize,
) -> Vec<Entity> {
    (0..=link_count)
        .map(|_| {
            let mut segment = commands.spawn((mesh.clone(), Transform::default(), ChildOf(root)));
            if let Some(material) = material {
                segment.insert(material.clone());
            }
            segment.id()
        })
        .collect()
}

fn update_cable_visuals(
    cables: Query<&CableVisual>,
    globals: Query<&GlobalTransform>,
    mut transforms: Query<&mut Transform>,
) {
    for cable in &cables {
        let root_inverse = globals.get(cable.root).expect("lamp root transform").affine().inverse();
        let anchor = globals.get(cable.anchor).expect("lamp anchor transform").translation();
        let shade = globals
            .get(cable.shade)
            .expect("lamp shade transform")
            .transform_point(cable.shade_attachment);
        let points = std::iter::once(anchor)
            .chain(
                cable
                    .links
                    .iter()
                    .map(|entity| globals.get(*entity).expect("cable link transform").translation()),
            )
            .chain(std::iter::once(shade))
            .map(|point| root_inverse.transform_point3(point))
            .collect::<Vec<_>>();
        for (segment, pair) in cable.segments.iter().zip(points.windows(2)) {
            let difference = pair[1] - pair[0];
            *transforms.get_mut(*segment).expect("cable segment transform") = Transform {
                translation: (pair[0] + pair[1]) * 0.5,
                rotation: Quat::from_rotation_arc(Vec3::Y, difference.normalize()),
                scale: Vec3::new(1.0, difference.length() / cable.mesh_length, 1.0),
            };
        }
    }
}
