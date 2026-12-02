# ADR-0006: Typed cross-module relationships

- Status: Proposed

## Decision
Represent cross-module composition as explicit typed relationships with cardinality, ownership and delete semantics. Do not copy/flatten fields.

## Consequences
Preserves data integrity and module ownership; relationship resolver and migration validation are required.
