# Enemy presentation

## Requirements
* A gunner has one visible hairstyle.
* A gunner's body follows its animation without visible self-intersection.

## Behaviour scenarios
### 1. A gunner loads one hairstyle
1. A level contains a gunner.
2. The gunner loads.
3. The gunner has exactly one hairstyle asset root.

### 2. A gunner's ragdoll colliders do not overlap
1. An engaged gunner has ragdoll colliders.
2. The gunner's animation advances.
3. Unjointed collider pairs do not penetrate each other by more than 0.04 m.

### 3. A gunner's ragdoll colliders follow its animation
1. An engaged gunner has ragdoll colliders.
2. The gunner's animation advances.
3. Each body-part collider remains aligned with the corresponding skinned mesh: its center differs by at most 0.08 m and its extents by at most 0.15 m.
