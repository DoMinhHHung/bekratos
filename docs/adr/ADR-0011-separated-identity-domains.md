# ADR-0011: Separate identity domains

- Status: Proposed

## Decision
Platform users and customer-app users are separate trust domains with distinct issuers, signing keys, sessions and authorization.

## Consequences
Prevents privilege crossover; customer Auth modules must not authenticate Control Plane admins.
