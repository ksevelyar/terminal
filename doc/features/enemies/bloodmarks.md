# Blood marks

## Requirements
* Bullets that hit an enemy leave blood marks.
* Blood marks are circular surface marks.
* Larger-caliber ammunition leaves larger blood marks.
* An enemy retains at most 24 blood marks, replacing the oldest mark first.

## Behaviour scenarios
### 1. A player bullet creates a blood mark
1. A gunner and a player spawn 5 m apart.
2. The player shoots the gunner's head.
3. One blood mark appears.

### 2. A blood mark uses a circular surface patch
1. A gunner and a player spawn 5 m apart.
2. The player shoots the gunner's head.
3. A blood mark appears.
4. The mark's mesh has at least eight vertices for the circular patch.

### 3. A 12-gauge slug creates a larger mark than a 9 mm bullet
1. A gunner and a player spawn 5 m apart.
2. The player hits the gunner's head with a 9 mm pistol round.
3. A blood mark appears.
4. The player hits the same body part with a 12-gauge slug.
5. A second blood mark appears.
6. The marks' UV coordinates indicate that the 12-gauge mark covers a larger surface patch.

### 4. The oldest blood mark is replaced when the limit is exceeded
1. A gunner and a player spawn 5 m apart.
2. The player hits the gunner's head.
3. A blood mark appears.
4. The player fires 24 more hits at the same body part.
5. The gunner has 24 blood marks.
6. The first blood mark has been removed.
