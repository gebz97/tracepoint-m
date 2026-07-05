# Stage 4: Lifecycle Environments & Content Promotion

## Objective
Implement lifecycle environments (dev → qa → staging → prod) with thin-reference content views. Promotion must be O(1) — a pointer swap, not a copy.

## Scope
- Environment CRUD (user-defined, ordered DAG — not hardcoded)
- Content view creation with filter rules (package include/exclude, errata by severity/date)
- Thin content views: a query + snapshot timestamp over the CAS store
- Composite content views: union of multiple content views
- Environment promotion: flip CAS pointer to the new environment
- Incremental updates (atomic append to snapshot)
- Rollback: restore previous environment pointer — O(1), not O(n)

## Out of Scope
- Activation keys using content views (Stage 6)
- Errata matching (Stage 7)
- Client repo configuration (Stage 5)

## Key Decisions
- Content views are PostgreSQL views + snapshot timestamps, not materialized copies
- Promotion updates a single `environment.content_view_id` pointer — no package copying
- Composites are unions resolved at query time, indexed for performance
- Rollback is a single UPDATE on the environment row
- Filter rules are stored as PostgreSQL JSONB with a CHECK constraint — validated at write time

## Acceptance Criteria
- Create environment chain: `dev → qa → prod` (4 environments including Library)
- Publish content view with 10k packages — completes in <1s
- Promote content view from dev → qa — one row update, <100ms
- Rollback to previous version — one row update, <100ms
- Composite view of 3 content views resolves correctly at query time
- Incremental update (add 1 package) — completes in <10ms
