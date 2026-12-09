# Architecture
economy of complexity is main goal, each moving part should be justified

## Module boundaries

`main.rs` is a small orchestrator that assembles and starts the application. Application logic belongs in modules.

Each first-level module groups a cohesive area of responsibility and provides a clear interface to other first-level modules. A module may implement behavior itself or delegate to nested modules.

First-level modules communicate through each other's interfaces rather than depending on internal modules. These interfaces are module facades.

## movement.rs
The movement module resolves player and enemy motion against gravity and world geometry. Enemies use the same simulation to evaluate candidate directions.
