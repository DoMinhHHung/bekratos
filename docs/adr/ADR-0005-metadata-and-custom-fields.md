# ADR-0005: Metadata and custom fields

- Status: Proposed

## Decision
Use stable field/entity IDs and typed metadata. Store MVP custom attributes in validated JSONB; core relational fields remain typed columns.

## Consequences
Avoids DDL per custom field and enables schema validation. JSONB querying/indexing is bounded to supported operations.
