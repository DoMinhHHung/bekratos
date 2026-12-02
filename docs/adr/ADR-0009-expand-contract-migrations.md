# ADR-0009: Expand-and-contract migrations

- Status: Proposed

## Decision
Classify schema changes and prefer expand/backfill/contract. Destructive changes require preview, impact analysis, backup/recovery plan and explicit confirmation.

## Consequences
Safer rolling upgrades; irreversible transformations cannot be automatically rolled back.
