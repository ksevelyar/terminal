# Viewpoints

## Requirements
* Players can select the previous and next map viewpoints.
* Viewpoint navigation wraps at both ends of the viewpoint list.
* Selecting a viewpoint resets player position and look direction.
* Restarting a map selects its first viewpoint.

## Behaviour scenarios
### 1. Comma selects the previous viewpoint and period selects the next
1. A map has three viewpoints, and the first is selected.
2. Press period. The second viewpoint is selected.
3. Press comma. The first viewpoint is selected again.

### 2. Viewpoint selection wraps in both directions
1. A map has three viewpoints, and the first is selected.
2. Press comma. The third viewpoint is selected.
3. Press period. The first viewpoint is selected again.

### 3. Switching viewpoints resets player position and look direction
1. A map has multiple viewpoints with different positions and look directions.
2. Press period to select the second viewpoint.
3. The player moves to the second viewpoint and faces its look direction.

### 4. Restarting selects the first viewpoint
1. A player selects the second viewpoint on test-room.
2. The game ends, and the player presses Space to restart.
3. The first viewpoint is selected, and the player starts at its position facing its look direction.
