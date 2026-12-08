# Map assembly

Maps can be assembled from separate Blender scenes. Empty markers at connection centers identify where the scenes join.

## Authoring

In each section, parent static collision geometry to an Empty named `Static geometry`. Keep dynamic objects, including lamps, doors, props, and enemy markers, outside this hierarchy. Export the Empty and its children with the section.

## Requirements
* Connected map sections align at their matching connection points.
* A player cannot walk through a section's static walls.

## Behaviour scenarios
### 1. Underground levels align with the tower
1. The tower has connection points for four underground levels, and each level has a matching entrance connection.
2. Assemble the tower and underground levels.
3. Each entrance aligns with its matching tower connection in position, orientation, and scale.

### 2. A player is stopped by a section wall
1. A player walks toward a wall in the test room.
2. The player reaches the wall but cannot walk through it.
