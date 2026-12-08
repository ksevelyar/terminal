# Hanging lamps

## Current iteration

The test room contains four Blender-authored lamps with cable and fixture physics. Shots to the cable or shade affect the simulated lamp.

## Authoring

The reusable `Office | Hanging lamp` collection is authored in `assets/models/office.blend` and linked as collection instances in `assets/levels/test-room.blend`. Its `Cable top` and `Cable bottom` empties mark the attachment points at rest. The distance between those points defines the cable length; changing that distance in Blender must not require a separate length setting in Rust. When authoring a different length, move `Cable bottom` and `Lamp shade` together and adjust the cable mesh to span the two attachment points. The runtime uses the authored cable mesh and material for the moving segments. This iteration supports vertically hanging lamps with unit instance scale and rotation about the vertical axis.

After editing the lamp or room, re-export `test-room.glb` from the active scene with glTF **Punctual Lights** enabled. The GLB contains the lamp geometry and spotlights; Bevy does not read the blend files at runtime.

## Requirements
* A reusable Blender-authored lamp can be placed in a level section, including multiple lamps in the same section.
* A lamp's visible cable length and simulated swing reflect the distance between its authored attachment points.
* Hanging lamps are still when they spawn.
* Shooting a lamp's shade or cable makes it swing visibly; other lamps remain independently suspended.
* The cable stays connected to the ceiling and the moving fixture. The shade, diffuser and light move together.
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

### 7. A section contains reusable hanging lamps
1. A level author places two instances of the reusable lamp in a Blender-authored section.
2. A player enters the section.
3. Both lamps appear at their authored positions with their cables, fixtures and lights.
4. Restarting the section does not create extra lamps.

### 8. Lamps swing independently and their parts stay connected
1. A player shoots one of two hanging lamps in a section.
2. The shot lamp swings while the other lamp remains still.
3. The shot lamp's cable remains connected to its ceiling attachment and moving fixture.
4. Its shade, diffuser and light move together.

### 9. Authored cable length changes the swing
1. A level author places two lamps with different distances between their cable attachment points.
2. A player enters the section and sees that the cables have the authored lengths.
3. The player shoots each lamp and observes its swing.
4. The longer lamp has a longer swing period, consistent with its authored cable length.

### 10. Shooting a lamp cable makes the lamp swing
1. A player shoots the cable of a hanging lamp.
2. The cable moves from the impact and remains connected to the ceiling and fixture.
3. The fixture swings as a result of the cable's motion.
