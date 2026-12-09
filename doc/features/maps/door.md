# Door

## Requirements
* A door opens when a player comes within 7 m.
* Both door panels open together.
* A player can pass through an open door.
* A door closes when the player is at least 7 m away.

## Behaviour scenarios
### 1. A player walks through an opening door and it closes behind them
1. A player stands outside the intro tower, more than 7 m from its closed door, facing the doorway.
2. The player walks toward the door. Both panels remain closed until the player comes within 7 m.
3. Both panels begin opening together.
4. The player walks through the doorway and continues more than 7 m beyond it.
5. Both panels close behind the player.

### 2. Doors in different sections operate independently
1. The tower and corridors each contain a door with the same instance name.
2. A player approaches the tower door; it opens while the corridor door remains closed.
3. The player approaches the corridor door; it opens while the tower door closes.
