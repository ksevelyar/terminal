# Screenshots

## Requirements
* Screenshots capture either a named map viewpoint or a position and look-at point specified with `--viewpoint=x,y,z:x,y,z`.
* Screenshots are named `<version>-<scenario>-<viewpoint>.png`, using normalized coordinates separated by hyphens and an underscore for specified viewpoints, with negative signs retained.
* Selecting an unknown viewpoint reports the viewpoints available for that map.
* Invalid specified viewpoints are rejected with an actionable error.
* Collision inspection screenshots hide weapons and show inspection visuals.
* A screenshot request saves an image and exits without starting an interactive game.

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

### 5. The screenshot app captures a specified viewpoint
1. Specify position `(10, 1.9, 7)` and look-at point `(0, 2, 2)` for test-room.
2. Request a screenshot.
3. The image is captured from the specified position, facing the specified point.
4. The image is saved as `<version>-test-room-10-1.9-7_0-2-2.png`.

### 6. The screenshot app rejects a viewpoint with missing coordinates
1. Specify `--viewpoint=10,1.9:0,2,2` for test-room.
2. Request a screenshot.
3. The app reports: `Invalid viewpoint '10,1.9:0,2,2': expected position and look-at coordinates in x,y,z:x,y,z format.`
4. No image is captured.

### 7. A user requests a screenshot from the application
1. Start the application with a screenshot request and a test-room viewpoint.
2. The application saves the screenshot and exits successfully.

