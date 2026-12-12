# Command-line usage

Run commands from the repository root.

## Game

Start the intro map:

```bash
cargo run -- --map=intro
```

Start the test room:

```bash
cargo run -- --map=test-room
```

The default map is `intro`. Add `--fps=true` to show the frame rate or `--colliders=true` to show collider inspection visuals.

## Screenshots

Capture the test room from a named viewpoint:

```bash
cargo run -- --screenshot --map=test-room --viewpoint=control-room-entrance
```

Capture from a specified position and look-at point:

```bash
cargo run -- --screenshot --map=test-room --viewpoint=0,2,12:0,2,0
```

Coordinates use `x,y,z:x,y,z`: the first point is the camera position and the second is the point it faces. Without `--viewpoint`, the first viewpoint in the selected scenario is used. Screenshots are saved in `screenshots/`.

The application exits after saving the screenshot. Available maps and screenshot scenarios are `intro` (the default), `test-room`, `gunner-colliders`, and `gunners-ragdoll`. Add `--colliders=true` to show collider inspection visuals.

## Viewer

Open the gunner animation and collider viewer:

```bash
cargo run --features tools --bin viewer
```

Drag with the left mouse button to orbit and use the mouse wheel to zoom. Use the left and right arrow keys to change animation, `P` to pause or resume it, and `C` to toggle colliders and bones.

## Export level assets

After editing a level in Blender, export the levels with:

```bash
cargo run --features tools --bin export-assets
```

Blender must be available on `PATH`. This exports the intro tower, underground corridors, and test room from their `.blend` sources to `.glb` files.
