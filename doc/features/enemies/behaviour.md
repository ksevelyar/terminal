# Enemy behaviour

## Requirements
* Enemies patrol configured routes, wait at patrol points, and remain at spawn when no route is configured.
* Fighters detect continuously visible players after two seconds and gunners after four seconds.
* Visibility depends on an enemy's facing, range, and unobstructed line of sight.
* Losing sight before detection resets detection progress.
* Engaged enemies remain engaged after losing sight of the player.
* Enemies investigate audible gunshots and then resume patrol if they have not engaged the player.
* Louder gunshots can be heard from farther away and take priority over quieter or older sounds.
* Damaging an enemy immediately engages it with the player.
* Unalerted enemies do not attack players.
* Engaged gunners face the player.

## Behaviour scenarios
### 1. An enemy patrols when the player is not detected
1. A fighter has a patrol destination, and the player is hidden.
2. The fighter moves toward the destination.
3. The fighter reaches the destination.
4. The fighter remains in patrol and uses a moving animation.

### 2. An enemy cycles through its patrol points
1. A fighter has two successive patrol destinations, and the player is hidden.
2. The fighter reaches the first destination.
3. The fighter moves to the second destination.
4. The fighter remains in patrol.

### 3. An enemy waits between patrol points
1. A fighter has a patrol destination, and the player is hidden.
2. The fighter reaches the destination.
3. The fighter waits near the destination.
4. The fighter resumes moving and returns toward its starting point.

### 4. An enemy with a default patrol stays at its spawn point
1. A fighter's patrol route contains only its starting point, and the player is hidden.
2. Time passes.
3. The fighter remains at its spawn point.
4. The fighter remains in patrol.

### 5. An enemy returns to patrol after reaching an investigated sound
1. A fighter is patrolling, and the player is hidden.
2. An audible pistol shot occurs away from the fighter.
3. The fighter starts investigating the shot's position.
4. The fighter reaches the sound position.
5. The fighter returns to patrol.
6. The fighter resumes its patrol route.

### 6. A fighter detects a visible player after two seconds
1. A player stands within sight in front of a stationary fighter.
2. The player remains visible for less than two seconds.
3. The fighter has not engaged the player.
4. The player remains visible beyond the detection interval.
5. The fighter engages the player.

### 7. A gunner detects a visible player after four seconds
1. A player stands within sight in front of a stationary gunner.
2. The player remains visible for less than four seconds.
3. The gunner has not engaged the player.
4. The player remains visible beyond the detection interval.
5. The gunner engages the player.

### 8. A fighter does not detect a player outside its visibility cone
1. A player stands to the side of a fighter, outside its field of view.
2. Time passes.
3. The fighter remains in patrol.

### 9. A fighter does not detect a player behind it
1. A player stands behind a fighter's visible facing direction.
2. Time passes.
3. The fighter remains in patrol.

### 10. A gunner does not detect a player outside its visibility range
1. A player stands 13 m in front of a gunner.
2. Time passes.
3. The gunner remains in patrol.

### 11. A wall blocks an enemy's visibility
1. A wall stands between a fighter and a player in front of it.
2. Time passes.
3. The fighter remains in patrol.

### 12. Interrupted visibility resets an enemy's detection progress
1. A player stands within sight in front of a fighter.
2. The player remains visible for less than the detection interval.
3. The fighter remains in patrol.
4. The player moves out of sight briefly.
5. The player returns to view for the same interval.
6. The fighter remains in patrol.
7. The player stays visible beyond the detection interval.
8. The fighter engages the player.

### 13. An engaged enemy remains engaged after losing sight of the player
1. A player stands within sight in front of a fighter.
2. The fighter detects and engages the player.
3. The player moves out of sight.
4. Time passes.
5. The fighter remains engaged.

### 14. An audible gunshot starts an investigation
1. A fighter is patrolling, and the player is hidden.
2. A pistol shot occurs 2 m from the fighter.
3. The fighter starts investigating the shot's position.

### 15. An inaudible gunshot does not interrupt patrol
1. A fighter is patrolling, and the player is hidden.
2. A pistol shot occurs 6 m from the fighter.
3. The fighter remains in patrol.

### 16. A louder gunshot replaces the current investigation
1. A fighter is patrolling, and the player is hidden.
2. An audible pistol shot occurs.
3. The fighter starts investigating the pistol shot's position.
4. A louder shotgun blast occurs at another position.
5. The fighter switches its investigation to the shotgun's position.

### 17. A newer equally loud gunshot replaces the current investigation
1. A fighter is patrolling, and the player is hidden.
2. An audible pistol shot occurs.
3. The fighter starts investigating the shot's position.
4. A second pistol shot occurs at an equally distant position.
5. The fighter switches its investigation to the newer shot's position.

### 18. Weapon loudness determines gunshot audibility
1. A fighter is patrolling, and the player is hidden.
2. A pistol shot occurs 8 m from the fighter.
3. The fighter remains in patrol.
4. In a separate run with the same setup, a shotgun blast occurs 8 m from the fighter.
5. The fighter starts investigating the shotgun blast's position.

### 19. Damaging an enemy immediately engages it with the player
1. A fighter is patrolling, and the player is hidden.
2. The fighter receives a damage event.
3. The fighter engages the player on the next update.

### 20. An engaged gunner turns toward the player
1. A player stands behind a patrolling gunner.
2. The gunner receives a damage event.
3. The gunner enters its attack animation.
4. The gunner's visible front faces the player.

### 21. An unalerted enemy does not attack the player
1. A player is visible to a fighter that has not detected them yet.
2. Time passes for less than the detection interval.
3. The fighter remains in patrol.
4. The fighter does not play an attack animation.
5. The player's health remains unchanged.
