use super::super::support;
use super::support::is_descendant_of;
use super::support::{find_enemy_animator, find_ragdoll_body, simulate_enemy_near_player};
use avian3d::prelude::*;
use bevy::mesh::skinning::SkinnedMesh;
use bevy::prelude::*;
use bevy::world_serialization::WorldAssetRoot;
use std::collections::{HashMap, HashSet};
use terminal::enemies::{AnimationState, EnemyActivity};
use terminal::enemies::{Dying, EnemyBehavior, EnemyKind};
use terminal::health::Health;
use terminal::player::Player;
use terminal::ragdoll::{BoneMap, list_ragdoll_limbs};
use terminal::ragdoll::{OwnedByCharacter, RagdollBodyPart};

#[derive(Clone)]
struct BoneState {
    entity: Entity,
    name: Box<str>,
    transform: GlobalTransform,
}

fn capture_gunner_bone_states(app: &mut App, gunner: Entity) -> Vec<BoneState> {
    let armature = find_enemy_animator(app, gunner);
    let skinned_mesh_joints = app
        .world_mut()
        .query::<(Entity, &SkinnedMesh)>()
        .iter(app.world())
        .map(|(entity, skinned_mesh)| (entity, skinned_mesh.joints.clone()))
        .collect::<Vec<_>>();
    let skeletal_bone_entities = skinned_mesh_joints
        .into_iter()
        .filter(|(mesh_entity, _)| is_descendant_of(app, *mesh_entity, armature))
        .flat_map(|(_, joint_entities)| joint_entities)
        .collect::<HashSet<_>>();
    app.world_mut()
        .query::<(Entity, &Name, &GlobalTransform)>()
        .iter(app.world())
        .filter(|(entity, _, _)| skeletal_bone_entities.contains(entity))
        .map(|(entity, name, transform)| BoneState {
            entity,
            name: name.as_str().into(),
            transform: *transform,
        })
        .collect()
}

fn is_finger_bone(name: &str) -> bool {
    ["index_", "middle_", "pinky_", "ring_", "thumb_"]
        .iter()
        .any(|finger_prefix| name.starts_with(finger_prefix))
}

fn assert_gunner_bone_poses_are_preserved_at_ragdoll_activation(
    bone_states_before_headshot: &[BoneState],
    bone_states_after_activation: &[BoneState],
) {
    let maximum_position_change_meters = 0.01;
    let maximum_rotation_change_radians = 0.5_f32.to_radians();
    let changed_bones = bone_states_before_headshot
        .iter()
        .filter(|state_before_headshot| !is_finger_bone(&state_before_headshot.name))
        .filter_map(|state_before_headshot| {
            let state_after_activation = bone_states_after_activation
                .iter()
                .find(|state_after_activation| state_after_activation.entity == state_before_headshot.entity)
                .expect("every gunner bone should exist after ragdoll activation");
            let position_change_meters = state_after_activation
                .transform
                .translation()
                .distance(state_before_headshot.transform.translation());
            let rotation_dot_product = state_before_headshot
                .transform
                .rotation()
                .dot(state_after_activation.transform.rotation())
                .abs()
                .clamp(0.0, 1.0);
            let rotation_change_radians = 2.0 * rotation_dot_product.acos();
            let position_changed = position_change_meters > maximum_position_change_meters;
            let rotation_changed = rotation_change_radians > maximum_rotation_change_radians;
            (position_changed || rotation_changed).then(|| {
                let rotation_change_degrees = rotation_change_radians.to_degrees();
                format!(
                    "{}: shift={position_change_meters:.6}m rotation={rotation_change_degrees:.2}°",
                    state_before_headshot.name,
                )
            })
        })
        .collect::<Vec<_>>();
    assert!(
        changed_bones.is_empty(),
        "ragdoll activation must preserve every gunner bone pose:\n{}",
        changed_bones.join("\n"),
    );
}

fn find_ragdoll_bone_map(app: &mut App, enemy: Entity) -> BoneMap {
    app.world()
        .get::<BoneMap>(enemy)
        .cloned()
        .unwrap_or_else(|| panic!("enemy {enemy:?} should carry a bone map"))
}

#[test]
fn ragdoll_activation_preserves_gunner_bone_poses() {
    let (mut app, gunner) =
        simulate_enemy_near_player(EnemyKind::Gunner, EnemyBehavior::Engaged, 16, Vec3::new(5.0, 0.05, 0.0));
    let player_entity = app
        .world_mut()
        .query_filtered::<Entity, With<Player>>()
        .single(app.world())
        .expect("one player should spawn");
    app.world_mut().entity_mut(player_entity).insert(Health::new(100_000.0));
    wait_until_gunner_is_attacking(&mut app, gunner);
    let bone_states_before_headshot = capture_gunner_bone_states(&mut app, gunner);
    let head = find_ragdoll_body(&mut app, gunner, RagdollBodyPart::Head);

    support::aim_at_entity(&mut app, head);
    support::press_shot_button_before_physics(&mut app);
    let activation_wait_updates = 64;
    let mut bone_states_before_activation = bone_states_before_headshot.clone();
    let mut bone_states_after_activation = None;
    for _ in 0..activation_wait_updates {
        app.update();
        let bone_states_current = capture_gunner_bone_states(&mut app, gunner);
        let enemy_is_dying = app.world().entity(gunner).contains::<Dying>();
        let head_is_active = app.world().get::<RigidBodyDisabled>(head).is_none();
        if enemy_is_dying && head_is_active {
            bone_states_after_activation = Some(bone_states_current);
            break;
        }
        bone_states_before_activation = bone_states_current;
    }
    let bone_states_after_activation =
        bone_states_after_activation.expect("gunner ragdoll should activate within the shot");
    assert_gunner_bone_poses_are_preserved_at_ragdoll_activation(
        &bone_states_before_activation,
        &bone_states_after_activation,
    );
}

#[test]
fn gunner_loads_one_hairstyle() {
    let (app, gunner) =
        simulate_enemy_near_player(EnemyKind::Gunner, EnemyBehavior::Patrol, 0, Vec3::new(5.0, 0.05, 0.0));
    let hair_root_count = app.world().get::<Children>(gunner).map_or(0, |children| {
        children
            .iter()
            .filter(|child| app.world().get::<WorldAssetRoot>(*child).is_some())
            .count()
    });
    assert_eq!(hair_root_count, 1, "gunner should load exactly one hairstyle");
}

#[derive(Debug)]
struct HullSkinMeasurement {
    body_part: RagdollBodyPart,
    collider_center: Vec3,
    collider_extents: Vec3,
    skinned_center: Vec3,
    skinned_extents: Vec3,
    skinned_vertex_count: usize,
}

fn collect_joint_subtree(app: &App, root_joint: Entity) -> HashSet<Entity> {
    let mut included_joints = HashSet::from([root_joint]);
    let mut pending_joints = vec![root_joint];
    while let Some(joint_entity) = pending_joints.pop() {
        if let Some(children) = app.world().get::<Children>(joint_entity) {
            for child in children.iter() {
                if included_joints.insert(child) {
                    pending_joints.push(child);
                }
            }
        }
    }
    included_joints
}

fn collect_skinned_vertices_by_joint(app: &mut App) -> HashMap<Entity, Vec<Vec3>> {
    use bevy::mesh::skinning::SkinnedMeshInverseBindposes;
    use bevy::mesh::{Mesh, Mesh3d, VertexAttributeValues};
    let mut transforms = app.world_mut().query::<&GlobalTransform>();
    let mut skinned_meshes = app.world_mut().query::<(&Mesh3d, &SkinnedMesh)>();
    let mesh_assets = app.world().resource::<Assets<Mesh>>();
    let bindpose_assets = app.world().resource::<Assets<SkinnedMeshInverseBindposes>>();
    let mut vertices_by_joint = HashMap::<Entity, Vec<Vec3>>::new();
    for (mesh3d, skin) in skinned_meshes.iter(app.world()) {
        let Some(mesh) = mesh_assets.get(&mesh3d.0) else {
            continue;
        };
        let Some(inverse_bindposes) = bindpose_assets.get(&skin.inverse_bindposes) else {
            continue;
        };
        let VertexAttributeValues::Float32x3(positions) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION).expect("mesh positions")
        else {
            continue;
        };
        let VertexAttributeValues::Uint16x4(joint_indices) =
            mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX).expect("joint indices")
        else {
            continue;
        };
        let VertexAttributeValues::Float32x4(joint_weights) =
            mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT).expect("joint weights")
        else {
            continue;
        };
        let vertex_is_in_triangle: HashSet<usize> = mesh.indices().expect("mesh indices").iter().collect();
        for ((mesh_joint_indices, weights), (vertex_index, vertex_position)) in joint_indices
            .iter()
            .zip(joint_weights.iter())
            .zip(positions.iter().enumerate())
        {
            if !vertex_is_in_triangle.contains(&vertex_index) {
                continue;
            }
            let (strongest_index, strongest_weight) = weights
                .iter()
                .enumerate()
                .max_by(|(_, left_weight), (_, right_weight)| left_weight.total_cmp(right_weight))
                .expect("every vertex should carry weights");
            if *strongest_weight <= 0.0 {
                continue;
            }
            let joint_entity = skin.joints[mesh_joint_indices[strongest_index] as usize];
            let joint_transform = transforms.get(app.world(), joint_entity).expect("joint transform");
            let vertex_in_bind_joint = inverse_bindposes
                .get(mesh_joint_indices[strongest_index] as usize)
                .expect("inverse bindpose")
                .transform_point3(Vec3::from_array(*vertex_position));
            vertices_by_joint
                .entry(joint_entity)
                .or_default()
                .push(joint_transform.transform_point(vertex_in_bind_joint));
        }
    }
    vertices_by_joint
}

fn capture_ragdoll_bodies(app: &mut App, gunner: Entity) -> Vec<(RagdollBodyPart, Position, Rotation, Collider)> {
    let mut body_query = app
        .world_mut()
        .query_filtered::<(&RagdollBodyPart, &OwnedByCharacter, &Position, &Rotation, &Collider), ()>();
    body_query
        .iter(app.world())
        .filter(|(_, owner, _, _, _)| owner.get_owner() == gunner)
        .map(|(body_part, _, position, rotation, collider)| (*body_part, *position, *rotation, collider.clone()))
        .collect()
}

fn measure_hull_colliders_against_skin(app: &mut App, gunner: Entity) -> Vec<HullSkinMeasurement> {
    let bone_map = find_ragdoll_bone_map(app, gunner);
    let vertices_by_joint = collect_skinned_vertices_by_joint(app);
    let body_snapshot = capture_ragdoll_bodies(app, gunner);
    body_snapshot
        .into_iter()
        .map(|(body_part, position, rotation, collider)| {
            let specification = list_ragdoll_limbs()
                .iter()
                .find(|specification| specification.get_body_part() == body_part)
                .expect("every body part should have a limb specification");
            let (hull_center, hull_extents) = match collider.shape().as_typed_shape() {
                avian3d::parry::shape::TypedShape::ConvexPolyhedron(hull) => {
                    let world_hull_points: Vec<Vec3> = hull
                        .points()
                        .iter()
                        .map(|point| position.0 + rotation.0 * Vec3::new(point.x, point.y, point.z))
                        .collect();
                    let hull_min = world_hull_points
                        .iter()
                        .fold(Vec3::MAX, |bounds, point| bounds.min(*point));
                    let hull_max = world_hull_points
                        .iter()
                        .fold(Vec3::MIN, |bounds, point| bounds.max(*point));
                    ((hull_min + hull_max) * 0.5, hull_max - hull_min)
                }
                other => panic!("unexpected collider shape {other:?}"),
            };
            let root_joint = bone_map
                .find_bone(specification.get_start_bone())
                .expect("root joint for subtree");
            let included_joints = if specification.covers_bone_subtree() {
                collect_joint_subtree(app, root_joint)
            } else {
                HashSet::from([root_joint])
            };
            let skinned_vertices: Vec<Vec3> = included_joints
                .iter()
                .filter_map(|joint_entity| vertices_by_joint.get(joint_entity))
                .flatten()
                .copied()
                .collect();
            assert!(
                !skinned_vertices.is_empty(),
                "subtree for {body_part:?} should skin some vertices"
            );
            let skinned_min = skinned_vertices
                .iter()
                .fold(Vec3::MAX, |bounds, point| bounds.min(*point));
            let skinned_max = skinned_vertices
                .iter()
                .fold(Vec3::MIN, |bounds, point| bounds.max(*point));
            HullSkinMeasurement {
                body_part,
                collider_center: hull_center,
                collider_extents: hull_extents,
                skinned_center: (skinned_min + skinned_max) * 0.5,
                skinned_extents: skinned_max - skinned_min,
                skinned_vertex_count: skinned_vertices.len(),
            }
        })
        .collect()
}

struct ColliderPairPenetration {
    first_part: RagdollBodyPart,
    second_part: RagdollBodyPart,
    is_jointed_pair: bool,
    penetration: f32,
}

fn measure_collider_pair_penetrations(app: &mut App, gunner: Entity) -> Vec<ColliderPairPenetration> {
    use avian3d::parry::query::contact;
    let body_snapshot = capture_ragdoll_bodies(app, gunner);
    let jointed_pairs: HashSet<(RagdollBodyPart, RagdollBodyPart)> = list_ragdoll_limbs()
        .iter()
        .filter_map(|specification| {
            specification
                .get_parent_body_part()
                .map(|parent| (parent, specification.get_body_part()))
        })
        .flat_map(|(parent, child)| [(parent, child), (child, parent)])
        .collect();
    let mut penetrations = Vec::new();
    for (first_index, (first_part, first_position, first_rotation, first_collider)) in body_snapshot.iter().enumerate()
    {
        for (second_part, second_position, second_rotation, second_collider) in &body_snapshot[first_index + 1..] {
            let first_shape = match first_collider.shape().as_typed_shape() {
                avian3d::parry::shape::TypedShape::ConvexPolyhedron(hull) => hull,
                other => panic!("unexpected collider shape {other:?}"),
            };
            let second_shape = match second_collider.shape().as_typed_shape() {
                avian3d::parry::shape::TypedShape::ConvexPolyhedron(hull) => hull,
                other => panic!("unexpected collider shape {other:?}"),
            };
            let first_pose = avian3d::parry::math::Pose3::from_parts(first_position.0, first_rotation.0);
            let second_pose = avian3d::parry::math::Pose3::from_parts(second_position.0, second_rotation.0);
            let separation_prediction = 0.0;
            let pair_contact = contact(
                &first_pose,
                first_shape,
                &second_pose,
                second_shape,
                separation_prediction,
            )
            .expect("convex hull contact query should be supported");
            let is_jointed_pair = jointed_pairs.contains(&(*first_part, *second_part));
            let penetration = pair_contact.map_or(0.0, |pair_contact| -pair_contact.dist);
            if penetration > 0.0 {
                penetrations.push(ColliderPairPenetration {
                    first_part: *first_part,
                    second_part: *second_part,
                    is_jointed_pair,
                    penetration,
                });
            }
        }
    }
    penetrations
}

#[test]
fn gunner_colliders_do_not_overlap() {
    let (mut app, gunner) =
        simulate_enemy_near_player(EnemyKind::Gunner, EnemyBehavior::Engaged, 32, Vec3::new(3.0, 0.05, 0.0));
    for _ in 0..16 {
        app.update();
    }
    let penetrations = measure_collider_pair_penetrations(&mut app, gunner);
    for penetration in &penetrations {
        println!(
            "{:?}/{:?}: jointed={}, penetration {:.3} m",
            penetration.first_part, penetration.second_part, penetration.is_jointed_pair, penetration.penetration,
        );
    }
    let maximum_unjointed_penetration = 0.04;
    let offending_rows: Vec<String> = penetrations
        .iter()
        .filter(|penetration| !penetration.is_jointed_pair && penetration.penetration > maximum_unjointed_penetration)
        .map(|penetration| {
            format!(
                "{:?}/{:?}: penetration {:.3} m",
                penetration.first_part, penetration.second_part, penetration.penetration,
            )
        })
        .collect();
    assert!(
        offending_rows.is_empty(),
        "unjointed ragdoll colliders should not overlap:\n{}",
        offending_rows.join("\n"),
    );
}

#[test]
fn gunner_colliders_follow_animation() {
    let (mut app, gunner) =
        simulate_enemy_near_player(EnemyKind::Gunner, EnemyBehavior::Engaged, 32, Vec3::new(3.0, 0.05, 0.0));
    for _ in 0..16 {
        app.update();
    }
    let measurements = measure_hull_colliders_against_skin(&mut app, gunner);
    let maximum_center_offset = 0.08;
    let maximum_extents_delta = 0.15;
    let offending_rows: Vec<String> = measurements
        .iter()
        .filter(|measurement| {
            let center_offset = (measurement.collider_center - measurement.skinned_center).length();
            let extents_delta = (measurement.collider_extents - measurement.skinned_extents)
                .abs()
                .max_element();
            center_offset > maximum_center_offset || extents_delta > maximum_extents_delta
        })
        .map(|measurement| {
            let center_delta = (measurement.collider_center - measurement.skinned_center).length();
            let extents_delta = (measurement.collider_extents - measurement.skinned_extents)
                .abs()
                .max_element();
            format!(
                "{:?}: center delta {center_delta:.3} m, extents delta {extents_delta:.3} m, vertices {}",
                measurement.body_part, measurement.skinned_vertex_count,
            )
        })
        .collect();
    assert!(
        offending_rows.is_empty(),
        "every hull collider should still cover its skinned mesh while the animation plays:\n{}",
        offending_rows.join("\n"),
    );
}

fn wait_until_gunner_is_attacking(app: &mut App, gunner: Entity) {
    let attack_wait_updates = 10_000;
    for _ in 0..attack_wait_updates {
        app.update();
        if app
            .world()
            .get::<EnemyActivity>(gunner)
            .is_some_and(|activity| activity.state == AnimationState::Attacking)
        {
            return;
        }
    }
    panic!("gunner {gunner:?} should enter the attacking animation within {attack_wait_updates} updates");
}
