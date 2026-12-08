# Screenshots

## Requirements
* Screenshots capture the selected map viewpoint.
* Screenshots are named `<version>-<scenario>-<viewpoint>.png`.
* Selecting an unknown viewpoint reports the viewpoints available for that map.
* Collision inspection screenshots hide weapons and show inspection visuals.

## Behaviour scenarios
### 1. The screenshot app captures a test-room frame
1. Select the `control-room-entrance` viewpoint on test-room and request a 64 by 64 screenshot.
2. An image is captured from the selected viewpoint. It is not uniformly colored or black.
3. One file named `<version>-test-room-control-room-entrance.png` is saved.

### 2. The screenshot app captures the intro dunes viewpoint by name
1. Select the `dunes` viewpoint on the intro map and request a screenshot.
2. One image is captured from the dunes viewpoint.
3. A file named `<version>-intro-dunes.png` is saved.

### 3. The screenshot app reports available viewpoints for an unknown name
1. Select the `dunes` viewpoint for test-room, which has no viewpoint by that name.
2. The screenshot app reports that `dunes` is an unknown viewpoint.

### 4. A collision inspection screenshot hides the player weapon
1. Enable collision inspection on a map with a gunner and request a 1440 by 1440 screenshot.
2. One image is captured and saved as `<version>-gunner-colliders-default.png`.
3. Weapons are hidden, and collision inspection visuals are enabled with red colliders and blue joint markers.
