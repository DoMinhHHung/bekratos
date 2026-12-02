# Security Policy

## Reporting

Do not open public issues for exploitable vulnerabilities.

Preferred channel: GitHub private vulnerability reporting / security advisories, if enabled for this repository by the owner.

If private vulnerability reporting is not yet enabled, contact the repository owner through their GitHub profile or an established private channel. Do not invent additional contact addresses.

## Target security invariants

These are the intended invariants for production readiness. They are not all enforced by the current foundation scaffolds:

- Every request is bound to an authenticated project and environment.
- Tenant context is derived server-side, never trusted from arbitrary client headers.
- PostgreSQL access uses least-privilege roles and enforced row isolation.
- Secrets, tokens, passwords and signed URLs must never be logged.
- Schema and migration operations are validated and audited.
- No destructive migration runs without an explicit plan and recoverability check.

The project is pre-production. Do not submit real customer data or credentials.
