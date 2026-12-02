# ADR-0013: Durable jobs and transactional outbox

- Status: Proposed

## Decision
Use PostgreSQL-backed durable jobs and transactional outbox in MVP. Handlers must be idempotent, leaseable, retryable and observable.

## Consequences
Avoids early broker operations; monitor database job load and retention.
