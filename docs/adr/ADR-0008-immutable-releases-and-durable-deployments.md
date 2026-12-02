# ADR-0008: Immutable releases and durable deployment

- Status: Proposed

## Decision
Editing creates a draft revision; deployment creates an immutable release. Deploy is a durable asynchronous job with persisted steps and smoke tests before activation.

## Consequences
Auditable and resumable deployment; requires leasing, idempotency and release state management.
