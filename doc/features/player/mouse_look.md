# Mouse look

## Requirements
* Mouse movement controls player yaw and pitch.
* Player pitch is limited to prevent overturning.
* Keyboard movement moves the player forward in their facing direction.

## Behaviour scenarios
### 1. Moving the mouse rotates player yaw
1. A player faces the starting direction.
2. Move the mouse to the right.
3. The player's yaw decreases.

### 2. Moving the mouse rotates player pitch
1. A player faces the starting direction.
2. Move the mouse vertically.
3. The player's pitch decreases.

### 3. Player pitch is clamped
1. A player repeatedly moves the mouse vertically in the same direction.
2. The player's pitch remains between -90 and 90 degrees.

### 4. Pressing W moves the player forward
1. A player faces the starting direction on level ground.
2. Press W.
3. The player moves forward.
