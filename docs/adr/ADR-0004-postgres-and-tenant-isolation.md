# ADR-0004: PostgreSQL and tenant isolation

- Status: Proposed

## Decision
PostgreSQL is authoritative. MVP uses shared tables, scoped identifiers, composite constraints and RLS. Runtime roles cannot bypass RLS.

## Consequences
Efficient operations and relational integrity; isolation tests and safe pooled-connection context are mandatory.
