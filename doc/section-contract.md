# Map section contract

## Maps and sections
A map consists of sections. Sections connect through matching connectors.

Each section organizes its content into these categories:

* **static**: non-moving collision geometry, such as walls and floors.
* **dynamic**: moving or interactive objects, such as doors and hanging lamps.
* **lights**: standalone fixed game lights. A light belonging to a dynamic object stays with that object.
* **dev**: preview and construction objects excluded from the game.
* **connectors**: markers identifying where sections join.

Export the game sections with `cargo run --features tools --bin export-assets`.
