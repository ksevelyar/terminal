# Architecture
economy of complexity is main goal, each moving part should be justified

## Module boundaries
`main.rs` is a small orchestrator that assembles and starts the application. Application logic belongs in modules.

Each first-level module groups a cohesive area of responsibility and provides a clear interface to other first-level modules. A module may implement behavior itself or delegate to nested modules.

First-level modules communicate through each other's interfaces rather than depending on internal modules. These interfaces are module facades.

## app.rs
* Assemble and configure the interactive, test, and screenshot applications.
* Set up logging, rendering, and screenshot capture.

## bloodmarks.rs
* Draw and manage blood marks on world and character surfaces.

## enemies.rs
* Spawn enemies and coordinate their behavior, perception, movement, and attacks.
* Manage enemy equipment, animations, and death.

## health.rs
* Track character health and apply damage.
* Report damage and death to other modules.

## maps.rs
* Define, build, and spawn maps, including geometry, objects, enemies, and viewpoints.
* Manage map loading and restart.

## movement.rs
* Resolve player and enemy motion against gravity and world geometry.
* Provide movement simulation for enemies to evaluate candidate directions.

## player.rs
* Spawn and control the player, camera, movement, and viewpoints.
* Manage player presentation, animations, and death.

## ragdoll.rs
* Build and synchronize character ragdoll bodies and joints with their skeletons.
* Activate ragdolls and apply impacts when characters die.
* Provide character body information and inspection visuals.

## screenshot.rs
* Select screenshot scenarios and run non-interactive captures from the main application.
* Prepare scenario-specific scenes and save screenshots before exiting.

## shooting.rs
* Define weapons and manage player weapon selection, ammunition, and reloading.
* Fire weapons, resolve hits, and communicate damage and impacts.
* Provide weapon presentation, muzzle flashes, and firing sounds.

## state.rs
* Manage game loading, play, pause, and restart states.
* Track readiness and collider inspection configuration.

## ui.rs
* Present the player HUD, pause menu, and game-over menu.
* Manage cursor visibility and collider inspection controls and visuals.
