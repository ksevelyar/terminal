use avian3d::prelude::*;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use core::time::Duration;

const STARTING_GROUND_DISTANCE: f32 = 4.0;
const MAXIMUM_STEP_HEIGHT: f32 = 0.4;
const GROUND_CONTACT_DISTANCE: f32 = 0.05;
const WALKABLE_NORMAL_Y: f32 = 0.2;

#[derive(SystemParam)]
pub(crate) struct Environment<'w, 's> {
    move_and_slide: MoveAndSlide<'w, 's>,
    gravity: Res<'w, Gravity>,
    time: Res<'w, Time>,
}

pub(crate) struct Body<'a> {
    pub(crate) filter: &'a SpatialQueryFilter,
    pub(crate) radius: f32,
    pub(crate) center_height_offset: f32,
    pub(crate) rest_offset: f32,
}

fn create_shape(body: &Body) -> Collider {
    let half_height = body.center_height_offset + body.rest_offset;
    Collider::capsule(body.radius, 2.0 * (half_height - body.radius))
}

fn slide(physics: &Environment, body: &Body, shape: &Collider, center: Vec3, velocity: Vec3) -> MoveAndSlideOutput {
    physics.move_and_slide.move_and_slide(
        shape,
        center,
        Quat::IDENTITY,
        velocity,
        Duration::from_secs_f32(physics.time.delta_secs()),
        &MoveAndSlideConfig::default(),
        body.filter,
        |_| MoveAndSlideHitResponse::Accept,
    )
}

pub(crate) fn is_path_clear(
    physics: &Environment,
    body: &Body,
    position: Vec3,
    direction: Dir3,
    distance: f32,
) -> bool {
    physics
        .move_and_slide
        .spatial_query
        .cast_shape(
            &create_shape(body),
            position + Vec3::Y * body.center_height_offset,
            Quat::IDENTITY,
            direction,
            &ShapeCastConfig {
                ignore_origin_penetration: true,
                ..ShapeCastConfig::from_max_distance(distance)
            },
            body.filter,
        )
        .is_none()
}

fn find_support(physics: &Environment, body: &Body, position: Vec3, distance: f32) -> Option<f32> {
    let mut shape = create_shape(body);
    shape.set_scale(Vec3::splat(0.99), 10);
    physics
        .move_and_slide
        .spatial_query
        .cast_shape(
            &shape,
            position + Vec3::Y * body.center_height_offset,
            Quat::IDENTITY,
            Dir3::NEG_Y,
            &ShapeCastConfig::from_max_distance(distance),
            body.filter,
        )
        .filter(|hit| hit.normal1.y >= WALKABLE_NORMAL_Y)
        .map(|hit| hit.distance)
}

fn step_up(physics: &Environment, body: &Body, position: Vec3, desired: Vec3) -> Option<Vec3> {
    let direction = desired.normalize_or_zero();
    if direction == Vec3::ZERO {
        return None;
    }
    let clearance = 0.02;
    let feet_height = position.y - body.rest_offset;
    let ground_origin = position.with_y(feet_height + GROUND_CONTACT_DISTANCE);
    let ground = physics.move_and_slide.spatial_query.cast_ray(
        ground_origin,
        Dir3::NEG_Y,
        GROUND_CONTACT_DISTANCE * 2.0,
        true,
        body.filter,
    )?;
    let ground_height = ground_origin.y - ground.distance;
    let probe_origin =
        (position + desired + direction * body.radius).with_y(feet_height + MAXIMUM_STEP_HEIGHT + clearance);
    let hit = physics.move_and_slide.spatial_query.cast_ray(
        probe_origin,
        Dir3::NEG_Y,
        MAXIMUM_STEP_HEIGHT + clearance,
        true,
        body.filter,
    )?;
    let height = probe_origin.y - hit.distance - ground_height;
    if height <= GROUND_CONTACT_DISTANCE || height > MAXIMUM_STEP_HEIGHT + 0.001 {
        return None;
    }
    let shape = create_shape(body);
    let center = position + Vec3::Y * body.center_height_offset;
    let raise = MAXIMUM_STEP_HEIGHT + clearance;
    let raised = slide(
        physics,
        body,
        &shape,
        center,
        Vec3::Y * (raise / physics.time.delta_secs()),
    );
    if raised.position.y - center.y < raise - 0.01 {
        return None;
    }
    let forward = slide(
        physics,
        body,
        &shape,
        raised.position,
        desired / physics.time.delta_secs(),
    );
    if (forward.position - raised.position).dot(direction) < desired.length() * 0.5 {
        return None;
    }
    let lowered = slide(
        physics,
        body,
        &shape,
        forward.position,
        Vec3::NEG_Y * (raise / physics.time.delta_secs()),
    );
    Some(position + lowered.position - center)
}

pub(crate) fn simulate(
    physics: &Environment,
    body: &Body,
    mut position: Vec3,
    mut velocity: LinearVelocity,
    desired: Vec3,
    jump_height: Option<f32>,
) -> (Vec3, LinearVelocity) {
    let delta_secs = physics.time.delta_secs();
    if delta_secs <= 0.0 {
        return (position, velocity);
    }
    let was_grounded = velocity.y <= 0.0 && find_support(physics, body, position, GROUND_CONTACT_DISTANCE).is_some();
    if was_grounded {
        velocity.y = jump_height.map_or(0.0, |height| (-2.0 * physics.gravity.0.y * height).max(0.0).sqrt());
    }
    let jumping = was_grounded && velocity.y > 0.0;
    velocity.y += physics.gravity.0.y * delta_secs;
    let previous_position = position;
    let shape_position = position + Vec3::Y * body.center_height_offset;
    let movement_velocity = desired / delta_secs + Vec3::Y * velocity.y;
    let shape = create_shape(body);
    let output = slide(physics, body, &shape, shape_position, movement_velocity);
    position += output.position - shape_position;
    velocity.y = output
        .projected_velocity
        .y
        .clamp(velocity.y.min(0.0), velocity.y.max(0.0));
    if was_grounded
        && !jumping
        && desired.length_squared() > 0.0
        && (position - previous_position).xz().dot(desired.xz()) < desired.xz().length_squared() * 0.1
        && let Some(step_position) = step_up(physics, body, previous_position, desired)
    {
        position = step_position;
        velocity.y = 0.0;
    }
    if was_grounded
        && !jumping
        && velocity.y <= 0.0
        && desired.length_squared() > 0.0
        && let Some(distance) = find_support(physics, body, position, MAXIMUM_STEP_HEIGHT)
        && distance > GROUND_CONTACT_DISTANCE
    {
        let shape_position = position + Vec3::Y * body.center_height_offset;
        let output = slide(
            physics,
            body,
            &shape,
            shape_position,
            Vec3::NEG_Y * (distance / delta_secs),
        );
        position += output.position - shape_position;
        velocity.y = 0.0;
    }
    (position, velocity)
}

pub(crate) fn find_ground_height(physics: &Environment, filter: &SpatialQueryFilter, anchor: Vec3) -> Option<f32> {
    physics
        .move_and_slide
        .spatial_query
        .cast_ray(anchor, Dir3::NEG_Y, STARTING_GROUND_DISTANCE, true, filter)
        .map(|hit| anchor.y - hit.distance)
}
