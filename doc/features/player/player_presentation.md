# Player presentation

## Requirements
* The player sees their held weapon from the camera view.
* The player's body and held weapon cast shadows.
* Player presentation responds to movement, firing, and reloading.
* Fired shots follow the combined player yaw and camera pitch.

## Behaviour scenarios
### 1. The player sees their weapon and its shadow
1. A player has a weapon.
2. The weapon is visible from the player's view.
3. The player's body and weapon cast shadows.

### 2. The player's animation changes when moving
1. A player is standing still.
2. The player moves forward.
3. The player's animation changes.

### 3. The player's animation changes when reloading
1. A player stands still and fires their weapon.
2. The player reloads.
3. The player's animation changes from idle to reloading.

### 4. A shot follows where the player is looking
1. A player looks in a direction that combines a turn and a vertical angle.
2. The player fires their weapon.
3. The shot travels in the direction the player is looking.
