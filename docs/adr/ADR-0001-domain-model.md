# ADR-0001: Domain hierarchy and ownership

- Status: Proposed

## Decision
Model `User → Organization → Project → Environment → Configuration Revision → Release`. Organization owns members and subscription; Project represents one backend; Environment scopes runtime data and deployment.

## Consequences
Supports team ownership and safe dev/stage/prod workflows. Requires environment-aware authorization and usage accounting.
