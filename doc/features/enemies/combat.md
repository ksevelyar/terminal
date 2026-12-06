# Combat

## Requirements
* Players and enemies can damage and kill each other.
* Fighter and gunner deaths drop their weapons and stop their attack animations.
* A killed moving fighter keeps its momentum.
* Shots to an enemy's head and hand can kill it.
* A killed enemy starts falling from its current pose.
* A dead player's camera follows their fallen head.

## Behaviour scenarios
### 1. A player damages a fighter on the first hit and kills it on the second
1. A fighter has enough health to survive one revolver shot but not two.
2. The player shoots the fighter in the head.
3. The fighter loses health but remains alive.
4. The player shoots the fighter in the head again.
5. The fighter dies.
6. The fighter drops its weapon.
7. The fighter's animation stops.

### 2. A fighter damages a player on the first hit and kills them on the second
1. An engaged fighter is near a player who has enough health to survive one katana hit but not two.
2. The fighter hits the player.
3. The player loses health but remains alive.
4. The fighter hits the player again.
5. The player's health reaches zero.
6. The game enters Game Over.

### 3. A killed fighter drops its weapon
1. An armed fighter is alive.
2. The player shoots the fighter in the head.
3. The fighter dies.
4. The weapon detaches from the fighter's hand.
5. The dropped weapon becomes a dynamic rigid body.

### 4. A killed gunner drops its weapon
1. An armed gunner is alive.
2. The player shoots the gunner in the head.
3. The gunner dies.
4. The weapon detaches from the gunner's hand.
5. The dropped weapon becomes a dynamic rigid body.

### 5. A killed fighter stops its attack animation
1. An engaged fighter is playing an animation.
2. The player shoots the fighter in the head.
3. The fighter dies.
4. The fighter's animation stops and remains stopped.

### 6. A killed gunner stops its attack animation
1. An engaged gunner is playing an animation.
2. The player shoots the gunner in the head.
3. The gunner dies.
4. The gunner's animation stops and remains stopped.

### 7. A fighter killed while running keeps its momentum
1. An engaged fighter is running toward a distant player.
2. The player shoots the fighter in the head.
3. The fighter's ragdoll activates.
4. Its pelvis retains at least half the fighter's running speed in the forward direction.

### 8. A gunner falls from its attack pose when the player kills it
1. An engaged gunner is attacking the player.
2. The player shoots the gunner in the head.
3. The gunner's ragdoll activates.
4. Its tested bones retain their positions and rotations within the test tolerances at the transition.

### 9. A head shot kills a fighter
1. A fighter is alive.
2. The player shoots the fighter in the head.
3. The hit body activates.
4. The hit body receives the expected kick.
5. The body settles within 10 seconds.

### 10. A head shot kills a gunner
1. A gunner is alive.
2. The player shoots the gunner in the head.
3. The hit body activates.
4. The hit body receives the expected kick.
5. The body settles within 10 seconds.

### 11. A hand shot kills a fighter
1. A fighter is alive.
2. The player shoots the fighter in the right hand.
3. The hit body activates.
4. The hit body receives the expected kick.
5. The body settles within 10 seconds.

### 12. A hand shot kills a gunner
1. A gunner is alive.
2. The player shoots the gunner in the right hand.
3. The hit body activates.
4. The hit body receives the expected kick.
5. The body settles within 10 seconds.

### 13. A gunner kills the player and the camera falls with the player's head
1. An engaged gunner is near the player.
2. The gunner shoots the player until the player dies.
3. The player's ragdoll activates.
4. The camera follows the player's falling head.

### 14. A fighter kills the player in melee and the camera falls with the player's head
1. An engaged fighter is near the player.
2. The fighter attacks the player until the player dies.
3. The player's ragdoll activates.
4. The camera follows the player's falling head.
