# ADR-0010: Object storage and quota accounting

- Status: Proposed

## Decision
Use S3-compatible object storage. Reserve bytes atomically in PostgreSQL before upload; verify/finalize, expire and reconcile abandoned reservations.

## Consequences
Prevents concurrent quota oversubscription; requires upload intents and cleanup jobs.
