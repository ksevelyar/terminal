# Player movement

## Requirements
* W moves the player forward.
* A moves the player left.
* S moves the player backward.
* D moves the player right.
* Players can walk up and down stairs.
* Players can walk over obstacles up to 0.4 m high.
* Players fall when they walk off an edge.
* Players can jump with Space or Backspace while on the ground.
* A jump raises the player's feet 1.0 m above the takeoff surface.
* Players can jump over a 0.6 m-high obstacle that they cannot walk over.

## Behaviour scenarios
### 1. A player walks up a staircase
1. A player stands at the foot of the test-room staircase, facing the steps.
2. The player holds W to walk up the staircase.
3. The player reaches the platform smoothly without jumping.

### 2. A player walks down a staircase
1. A player stands on the test-room platform, facing the descending steps.
2. The player holds W to walk down the staircase.
3. The player follows the steps smoothly and reaches the floor without jumping off.

### 3. A player walks off a platform
1. A player stands on the test-room platform, facing an open edge.
2. The player walks off the edge.
3. The player falls and lands on the floor below.

### 4. A player jumps off a platform
1. A player stands on the test-room platform, facing an open edge.
2. The player walks forward and presses Space.
3. The player rises, clears the edge, and lands on the floor below.

### 5. A player cannot walk over a small obstacle
1. A player stands in front of a cuboid obstacle that is 0.6 m high and 2 m long.
2. The player walks toward the obstacle.
3. The player is stopped by the obstacle.

### 6. A player jumps over a small obstacle
1. A player stands in front of a cuboid obstacle that is 0.6 m high and 2 m long, with room to jump.
2. The player walks forward and presses Backspace.
3. The player clears the obstacle and lands on the other side.
