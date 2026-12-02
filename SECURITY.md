# Security Policy

## Reporting

Do not open public issues for exploitable vulnerabilities. Contact the repository owner privately through GitHub's security advisory/reporting feature.

## Security invariants

- Every request is bound to an authenticated project and environment.
- Tenant context is derived server-side, never trusted from arbitrary client headers.
- PostgreSQL access uses least-privilege roles and enforced row isolation.
- Secrets, tokens, passwords and signed URLs must never be logged.
- Schema and migration operations are validated and audited.
- No destructive migration runs without an explicit plan and recoverability check.

The project is pre-production. Do not submit real customer data or credentials.
