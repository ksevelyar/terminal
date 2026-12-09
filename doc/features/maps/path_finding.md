# Path finding

## Requirements
* Players cannot walk through solid obstacles.
* Players can walk up and over stairs.
* Fighters navigate around obstacles to reach players.
* Fighters can navigate over stairs to reach players.

## Behaviour scenarios
### 1. A player pressing W is blocked by a pillar
1. A player faces a tall pillar from 6 m away.
2. The player holds W to walk toward it.
3. The player moves toward the pillar but does not pass its center.

### 2. A player pressing W is stopped by a pillar's south face
1. A player stands 2 m from the center of a pillar, facing it.
2. The player holds W to walk toward the pillar.
3. The player remains on the starting side of the pillar's far face.

### 3. A player walks over a staircase
1. A player faces a staircase.
2. The player holds W to walk forward.
3. The player ascends and descends smoothly without jumps and reaches the other side.

### 4. A fighter walks over a staircase to reach the player
1. An engaged fighter and a player are on opposite sides of a staircase.
2. The fighter pursues the player.
3. The fighter crosses the apex, comes within 3 m of the player, and starts attacking.

### 5. A fighter walks around a pillar to reach the player
1. An engaged fighter and a player are on opposite sides of a tall pillar.
2. The fighter pursues the player.
3. The fighter moves past the pillar, comes within 3 m of the player, and starts attacking.
