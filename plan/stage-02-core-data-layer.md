# Stage 2: PostgreSQL Schema & Core Data Layer

## Objective
Design and implement the core PostgreSQL schema, migrations, and data access layer that every feature will use. Tight PostgreSQL integration, no ORM, no query magic.

## Scope
- Database migrations (squashed, repeatable, idempotent)
- Core schema: hosts, repos, packages, content views, environments, activation keys, locations
- Raw SQL data access layer (parameterized queries, prepared statements, CTEs)
- Connection pooling configuration
- Migration tooling (apply, rollback, status)
- Performance baseline: schema must support 100k hosts, 1M packages, 10k repos without query degradation

## Out of Scope
- Business logic (lifecycle promotion, errata matching, registration)
- HTTP or gRPC API (Stage 3)
- Any application-level caching

## Key Decisions
- Raw SQL with prepared statements — no ORM // Actually ORM might be good to use in order to avoid impedance mismatch, but heavy use of prepared statements and stored procedures when optimal is encouraged
- Migrations use `sqlx` or `refinery` with squashed history
- Connection pooling via `deadpool-postgres` with sane defaults
- Schema-as-code: migrations live in the repo, are CI-verified, and produce a `schema.sql` artifact
- No embedded SQL — all queries live in version-controlled `.sql` files
- `LISTEN`/`NOTIFY` for cross-process event signaling (used later by workflow engine) // the workflow engine concept needs to be evaluated to begin with, this is a linux management solution, not a workflow orchestration engine

## Acceptance Criteria
- `migrate up` and `migrate down` complete cleanly on a fresh PostgreSQL 16+
- Insert 100k hosts, 1M package refs, 10k repos — queries return in <50ms // This goal might be a bit unrealistic
- Foreign key and index analysis shows no sequential scans on common query paths
- Migration rollback restores the previous schema state without data loss
- Connection pool handles 200 concurrent connections without starvation
