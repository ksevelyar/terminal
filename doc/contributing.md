## Documentation
* Requirements must not include implementation details.

## Style
* prefer functional style
* functions should start from verbs, unless tests or traits
* prefer expect over unwrap to document invariant
* rust edition is 2024, no mod.rs allowed

## Tests
* Flow for adding feature is to add requirements, write user scenarios for this requirements, then add feature tests for these requirements/scenarios, or modify existing tests.
* Only feature tests allowed
* Every feature test corresponds to one user scenario and vice versa.
* Name every feature test after its user scenario in snake case, omitting articles. `A user creates a chain` becomes `user_creates_chain`.
