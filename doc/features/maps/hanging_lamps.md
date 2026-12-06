# Hanging lamps

## Requirements
* Hanging lamps are still when they spawn.
* Shooting a lamp makes it swing visibly.
* A lamp swings like a pendulum whose period reflects its cable length.
* A lamp's swing loses amplitude over time.
* A shot lamp completes at least five swings within 15 seconds and settles within 50 seconds.

## Behaviour scenarios
### 1. A lamp hangs still when it spawns
1. A hanging lamp spawns.
2. The lamp settles within one second.

### 2. A shot lamp completes five swings within fifteen seconds
1. A player shoots a hanging lamp.
2. The lamp completes at least five alternating swings within 15 seconds.

### 3. A lamp's swing period matches its cable length
1. A hanging lamp has a 2.2 m cable.
2. A player shoots the lamp and observes its swing for 15 seconds.
3. Its average period is within 25% of the period expected for a pendulum of that length.

### 4. A lamp's swing amplitude decays monotonically
1. A player shoots a hanging lamp and observes its swing for 15 seconds.
2. Successive swing peaks on the same side become smaller.

### 5. A lamp's swing amplitude reflects bullet momentum
1. A player shoots a hanging lamp and observes its swing for 15 seconds.
2. The lamp's maximum horizontal displacement is between 0.1 m and 2 m.

### 6. A shot lamp settles within the documented time
1. A player shoots a hanging lamp.
2. The lamp's simulated body remains awake for 30 seconds.
3. The lamp settles within 50 seconds of the shot.
