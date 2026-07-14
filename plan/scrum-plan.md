# Tracepoint — Scrum Plan (10 Sprints)

Excludes `tpm-proxy`. Covers `tpm-server` and the Vue/TS web UI.

---

## Sprint 1 — Foundation & Data Layer

**Goal:** Bootable server with database migrations, core domain types, and connection pool.

### Stories

| ID | Story | Acceptance Criteria |
|----|-------|---------------------|
| S1-01 | Project scaffolding | `cargo check` passes, `main.rs` boots, structured logging (tracing-subscriber) initialized |
| S1-02 | Configuration loading | YAML config file loaded via `config.toml`/`config.yaml`: database URL, listen address, SSH key path, CAS store path |
| S1-03 | Database connection pool | `sqlx` pool connects to PostgreSQL 18+, health check query runs on startup |
| S1-04 | Migration system | `sqlx migrate run` applies all migrations cleanly. Down-migrations restore previous state. Migrations live in `migrations/` directory |
| S1-05 | Core domain types | `domain/` module: `Host`, `HostStatus`, `Fact`, `Repo`, `Package`, `ContentView`, `Environment`, `Errata`, `ErrataSeverity`, `ActivationKey`, `Group`, `Location`, `Task`, `TaskStatus` — all with `serde::Serialize`/`Deserialize` |
| S1-06 | Core schema migration | Tables: `hosts`, `host_facts`, `repos`, `packages`, `package_content_map`, `content_views`, `content_view_filters`, `environments`, `environment_content_views`, `errata`, `errata_packages`, `activation_keys`, `activation_key_repo_sets`, `groups`, `group_members`, `locations`, `location_proxies`, `tasks`, `task_spans`, `api_keys`, `audit_log`. Indexes on all foreign keys and common query columns |
| S1-07 | Host CRUD | Create, read, update, delete hosts via SeaORM. Query by name, OS, location, group |

### Technical Tasks
- Initialize tracing with `tracing-subscriber` (env-filter, JSON output)
- `AppState` struct: db pool, config, SSH key path, CAS store path
- SeaORM entity definitions for all core tables
- Connection pool configuration: max 200 connections, min 5, idle timeout 300s
- `sqlx` offline mode setup for CI (`sqlx prepare`)

### Dependencies
- PostgreSQL 18+ instance
- Cargo dependencies already added

### Definition of Done
- `cargo test` passes
- `cargo clippy` clean
- Migrations up/down on fresh PostgreSQL 18
- All domain types serialize/deserialize correctly

---

## Sprint 2 — Content Store (CAS)

**Goal:** Content-addressable blob storage with package dedup, sync, and garbage collection.

### Stories

| ID | Story | Acceptance Criteria |
|----|-------|---------------------|
| S2-01 | CAS blob store | Write blob → content hash → stored at `{store}/{algo}/{prefix}/{hash}.pkg`. Read by hash. Dedup: 1000 identical packages → 1 blob, refcount = 1000 |
| S2-02 | Package metadata extraction | Upload RPM → extract NEVRA, arch, size, provides, requires. Upload Deb → extract package info. Metadata stored in PostgreSQL |
| S2-03 | Repository CRUD | Create repo (name, url, type RPM/DEB). List repos. Delete repo (only if no content views reference it) |
| S2-04 | Parallel repo sync | Sync repo from remote URL. Concurrent downloads (configurable parallelism, default 8). Resumable via HTTP Range requests |
| S2-05 | Orphan detection & GC | Background task: scan CAS blobs, cross-reference refcount table, delete unreferenced blobs. Runs on configurable interval |
| S2-06 | Storage tiering | Primary: local filesystem (NVMe). Secondary: S3-compatible (cold). CAS layout supports both. GC respects tiering |

### Technical Tasks
- CAS module (`store/cas/`): `write_blob`, `read_blob`, `blob_exists`, `ref_count`
- Hash algorithm: BLAKE3 (fast, parallelizable)
- Sync module (`store/sync/`): concurrent download pool with `tokio::spawn` per package
- GC module (`store/gc/`): mark-and-sweep on refcount table
- PostgreSQL tables: `blobs` (hash, path, size, refcount), `repo_packages` (repo_id, package_id)
- RPM metadata extraction: parse lead + signature + header (no external tool dependency)
- Deb metadata extraction: extract control file from `.deb` archive

### Dependencies
- Sprint 1 (DB, domain types)
- Remote RPM/DEB repos for testing sync

### Definition of Done
- Upload 1000 duplicate packages → stored once, refcount = 1000
- Parallel sync of 10 repos completes without deadlock
- GC reclaims space when all refs removed
- Repo metadata queryable via PostgreSQL

---

## Sprint 3 — API Layer & Authentication

**Goal:** REST API with auth, search, pagination covering hosts and repos.

### Stories

| ID | Story | Acceptance Criteria |
|----|-------|---------------------|
| S3-01 | Axum router setup | Router with middleware stack: request logging, error recovery, CORS headers |
| S3-02 | API key auth | `X-API-Key` header auth. Keys stored in `api_keys` table. Valid → 200, missing → 401, invalid → 403 |
| S3-03 | Host endpoints | `GET /api/v1/hosts` (list, paginated), `GET /api/v1/hosts/:id`, `POST /api/v1/hosts`, `PUT /api/v1/hosts/:id`, `DELETE /api/v1/hosts/:id` |
| S3-04 | Repo endpoints | `GET /api/v1/repos`, `GET /api/v1/repos/:id`, `POST /api/v1/repos`, `DELETE /api/v1/repos/:id`, `POST /api/v1/repos/:id/sync` |
| S3-05 | Package endpoints | `GET /api/v1/packages` (searchable), `GET /api/v1/packages/:id` |
| S3-06 | Search & filter | Single query syntax across all list endpoints: `?search=name~web,os=rhel8,location=dc-east`. Maps to SQL WHERE clauses |
| S3-07 | Pagination | Offset-based: `?page=1&per_page=50`. Response includes `total_count`, `page`, `per_page` |
| S3-08 | Health endpoints | `GET /health` → 200 always. `GET /ready` → 200 when DB reachable |
| S3-09 | OpenAPI spec | Hand-written OpenAPI 3.1 spec covering all v1 endpoints |

### Technical Tasks
- Axum middleware: `request_id` (UUID per request), `request_logging` (method, path, status, duration)
- Error handler: domain errors → JSON `{ error: { code, message } }` with proper HTTP status
- Search parser: tokenize `key=value`, `key~value`, `key!=value` → SQL WHERE builder
- Pagination middleware or query extractor
- OpenAPI spec file at `docs/api/v1.yaml`

### Dependencies
- Sprint 1 (DB, domain types)
- Sprint 2 (repo/package data to query)

### Definition of Done
- `tpm host list` returns paginated hosts
- `tpm host list --search "name ~ web"` returns filtered results
- API key auth works end-to-end
- `GET /health` and `GET /ready` return correct status
- OpenAPI spec renders in Swagger UI

---

## Sprint 4 — Lifecycle Environments & Content Views

**Goal:** Content promotion through environments via pointer swaps, not copies.

### Stories

| ID | Story | Acceptance Criteria |
|----|-------|---------------------|
| S4-01 | Environment CRUD | Create, list, update, delete environments. Environments form an ordered DAG (not hardcoded names) |
| S4-02 | Content view creation | Create content view with filter rules (package name include/exclude, errata severity/date filters). Filter rules stored as JSONB |
| S4-03 | Content view publish | Publish content view → snapshot timestamp + query over CAS store. Completes in <1s for 10k packages |
| S4-04 | Content view promotion | Promote CV from env A → env B: single `UPDATE environments SET content_view_id = $1 WHERE id = $2`. <100ms |
| S4-05 | Rollback | Restore previous environment pointer: single UPDATE. O(1), not O(n) |
| S4-06 | Composite content views | Union of multiple CVs, resolved at query time, indexed for performance |
| S4-07 | Incremental updates | Append packages to an existing CV snapshot atomically |
| S4-08 | Environment & CV API endpoints | Full CRUD for environments and content views. Promotion/rollback endpoints |

### Technical Tasks
- Environment DAG: `environments` table with `parent_id` for ordering
- Content view = PostgreSQL view + snapshot timestamp (not materialized copy)
- Filter rules schema: JSONB with CHECK constraint validating rule structure
- Composite CV: union query with result caching (materialized view or indexed CTE)
- Promotion: update `environment.content_view_id` — one row, one query
- Rollback: update to previous `content_view_id` from `content_view_versions` history table

### Dependencies
- Sprint 2 (CAS, repos, packages)
- Sprint 3 (API layer for endpoints)

### Definition of Done
- Create env chain: dev → qa → prod
- Publish CV with 10k packages in <1s
- Promote CV dev → qa in <100ms
- Rollback in <100ms
- Composite CV of 3 CVs resolves correctly

---

## Sprint 5 — Host Registration & SSH Management

**Goal:** Agentless host registration and fact collection over SSH.

### Stories

| ID | Story | Acceptance Criteria |
|----|-------|---------------------|
| S5-01 | SSH connection pool | Pool of reusable SSH connections. Configurable max size. Handles 200 concurrent connections |
| S5-02 | Host registration endpoint | `POST /api/v1/hosts/register` with key, host IP, SSH user, SSH key path. Idempotent: re-register updates record |
| S5-03 | Fact collection over SSH | Execute command set on remote host via SSH. Parse output: architecture, kernel, OS release, DMI, network interfaces, installed packages |
| S5-04 | Repo config deployment | Generate repo file (`.repo`/`.list`/`.sources`) server-side, push over SSH, apply on host |
| S5-05 | Host health check | Periodic SSH ping. Configurable threshold (default: 3 failed checks → `unreachable`). Background task |
| S5-06 | Fact refresh scheduling | Configurable interval per host or global default. Background worker re-collects facts on schedule |
| S5-07 | Host registration API | `POST /api/v1/hosts/register`, `GET /api/v1/hosts/:id/facts`, `POST /api/v1/hosts/:id/refresh` |

### Technical Tasks
- SSH module (`ssh/`): `SshPool` struct wrapping `russh` client
- Connection reuse: key `(host, port, user)` → pooled connection
- Command execution: `exec(host, cmd) → (exit_code, stdout, stderr)`
- Fact parser: structured JSON extraction from command output (fallback: raw stdout)
- Repo config templates per distro family (RHEL, Debian, SUSE)
- Background health check worker: iterate hosts, SSH ping, update status
- `host_status` enum: `active`, `unreachable`, `stale`

### Dependencies
- Sprint 1 (host domain types, DB)
- Sprint 3 (API endpoints)

### Definition of Done
- Register a host over SSH in <5s
- Re-registering same host updates record
- Facts queryable in PostgreSQL after registration
- SSH connection pool handles 200 connections
- Host marked unreachable after 3 failed SSH checks

---

## Sprint 6 — Activation Keys & Host Groups

**Goal:** Multi-distro activation keys and flat host groups for bulk operations.

### Stories

| ID | Story | Acceptance Criteria |
|----|-------|---------------------|
| S6-01 | Activation key CRUD | Create, list, show, update, revoke keys. Key format: `TPM-{org}-{uuid}` |
| S6-02 | Multi-distro key binding | Key contains `distro_map`: `(os_family, version)` → repo sets to enable. Tabbed config in API |
| S6-03 | Key lifecycle | Expiry (TTL or absolute date), max-uses, revocation. Expired → 403. Revoked → 401 |
| S6-04 | Key usage audit | Append-only log: timestamp, host_id, resolved config per key use |
| S6-05 | Registration integration | Host registration endpoint resolves activation key → applies content view, environment, repo config |
| S6-06 | Host group CRUD | Create, list, show, delete groups. Static membership via junction table |
| S6-07 | Group membership management | Add/remove hosts from groups. A host belongs to N groups |
| S6-08 | Bulk action targeting | API endpoints accept `?group=<name>` to target all hosts in a group |
| S6-09 | Keys & groups API | Full REST endpoints for activation keys and groups |

### Technical Tasks
- Activation key entity with `distro_map` JSONB column
- Key resolution query: single `SELECT` by token → return full key config
- Key usage table: append-only, no update-in-place (avoids row contention)
- Group junction table: `group_members(group_id, host_id)` with composite index
- Bulk action API: accept group reference, resolve to host list, fan out to task engine (Sprint 8)

### Dependencies
- Sprint 4 (content views, environments for key binding)
- Sprint 5 (host registration for key resolution)

### Definition of Done
- Create key binding CV + env + repo set
- Register RHEL host with key → correct repos enabled
- Register Ubuntu host with different key → correct apt sources
- Expired key → 403, revoked key → 401
- Group with 3 hosts → bulk errata apply targets all 3

---

## Sprint 7 — Errata Management

**Goal:** Multi-source errata import, server-side matching, and affected host reporting.

### Stories

| ID | Story | Acceptance Criteria |
|----|-------|---------------------|
| S7-01 | Errata source ingestion | Pluggable `ErrataSource` trait. Implementations: Red Hat OVAL, Ubuntu USN, OSV.dev, NVD |
| S7-02 | Errata storage | Unified schema: CVE ID, severity, description, affected packages, fixed versions. Same table for all distros |
| S7-03 | Errata-to-package matching | Materialized view: `errata × installed_packages → applicable_errata`. Refreshed on import or fact update |
| S7-04 | Per-host errata query | `GET /api/v1/hosts/:id/errata` — computed on demand from materialized view, not cached per-host |
| S7-05 | Errata dashboard API | `GET /api/v1/errata?severity=critical` → list with host counts. <1s for 10k hosts |
| S7-06 | Critical errata webhook | New critical errata import triggers HTTP POST to configured URL |
| S7-07 | Errata content view filter | Filter rules can include/exclude errata by severity or date range |
| S7-08 | Errata import scheduling | Background task: periodic fetch from configured sources. Idempotent re-import |

### Technical Tasks
- `ErrataSource` trait: `async fn fetch() -> Vec<Erratum>`
- OVAL parser: XML → errata records
- USN parser: JSON → errata records
- OSV.dev parser: JSON → errata records
- NVD parser: JSON → CVE records mapped to errata
- Materialized view: `host_errata_applicable(host_id, erratum_id, severity, status)` — refresh on errata import or package fact update
- Webhook delivery: PostgreSQL-backed retry queue (no Redis)
- Content view filter evaluation: include/exclude errata by severity/date at query time

### Dependencies
- Sprint 2 (packages, repos for matching)
- Sprint 5 (host installed packages from SSH fact collection)
- Sprint 4 (content view filters)

### Definition of Done
- Ingest Red Hat OVAL for RHEL 8 → errata in PostgreSQL
- Ingest Ubuntu USN for 22.04 → same schema
- Host with vulnerable package → matched errata shows as applicable
- `tpm errata list --severity critical` returns in <1s for 10k hosts
- Critical errata import triggers webhook
- Materialized view refresh <30s for 100k hosts, 50k errata

---

## Sprint 8 — Workflow Engine

**Goal:** PostgreSQL-native async task queue for long-running operations.

### Stories

| ID | Story | Acceptance Criteria |
|----|-------|---------------------|
| S8-01 | Task queue core | `SELECT ... FROM tasks WHERE status = 'queued' ORDER BY priority, created_at FOR UPDATE SKIP LOCKED LIMIT 1`. No Redis, no external broker |
| S8-02 | Worker pools | Fast workers (4 tokio tasks): host lookups, errata checks. Slow workers (2 tokio tasks): content sync, bulk actions |
| S8-03 | Task lifecycle | States: `queued → running → completed \| failed \| cancelled`. State transitions logged to `task_spans` |
| S8-04 | LISTEN/NOTIFY wake-up | Workers sleep on `LISTEN task_enqueued`. New task → NOTIFY → worker wakes in <100ms. No polling |
| S8-05 | Cancellation | `PATCH /api/v1/tasks/:id/cancel` → sets `status = 'cancelling'`. Worker picks up on next heartbeat, kills tokio task, sets `cancelled` |
| S8-06 | Timeouts | Per-task-type configurable timeout. `tokio::time::timeout` wrapping step execution. Timed-out → force-cancel |
| S8-07 | Crash recovery | On startup: `UPDATE tasks SET status = 'queued' WHERE status = 'running'`. Orphaned tasks re-enqueued |
| S8-08 | DAG tasks | `tasks.depends_on` (array of task IDs). Workers evaluate dependencies before starting. Fan-out to N hosts, collect results |
| S8-09 | Task API endpoints | `GET /api/v1/tasks` (list, filterable by status), `GET /api/v1/tasks/:id`, `POST /api/v1/tasks/:id/cancel`, `POST /api/v1/tasks/:id/retry` |
| S8-10 | Webhook on state transitions | Task state change → HTTP POST to configured URL. PostgreSQL-backed retry queue |

### Technical Tasks
- Task entity: `id, name, status, priority, parent_task_id, depends_on (int[]), payload (JSONB), result (JSONB), created_at, started_at, completed_at, timeout_ms, max_retries, retry_count`
- Worker loop: poll → lock → execute → update status → release
- `LISTEN task_enqueued` in a dedicated tokio task per worker pool
- Cancellation: cooperative via `tokio_util::CancellationToken`
- DAG resolver: topological sort of `depends_on`, execute in dependency order
- Task spans: append-only `task_spans` table (task_id, step_name, status, duration_ms, error)
- Webhook delivery: separate worker, PostgreSQL retry queue with exponential backoff

### Dependencies
- Sprint 1 (DB, migrations)
- Sprint 3 (API for task endpoints)
- All previous sprints (content sync, errata import, bulk actions are task consumers)

### Definition of Done
- Enqueue 1000 fast tasks + 1 slow task → fast tasks complete first
- Cancel running task → `cancelled` within grace period
- Task timeout (5s) → auto-cancel
- Simulate crash mid-task → orphan re-enqueued on restart
- NOTIFY → worker picks up in <100ms
- DAG fan-out to 50 hosts → 50 parallel subtasks, 1 failure doesn't block others

---

## Sprint 9 — Multi-Location & UI Foundation

**Goal:** Location scoping for hosts/proxies. Vue project scaffolded with dashboard and host views.

### Stories

| ID | Story | Acceptance Criteria |
|----|-------|---------------------|
| S9-01 | Location CRUD | Create, list, update, delete locations. Flat list (not hierarchical) |
| S9-02 | Location-tagged hosts | Every host has `location_id`. Set at registration, changeable. Filtered queries: `?location=dc-east` |
| S9-03 | Location-scoped queries | `GET /api/v1/hosts?location=dc-east` returns only hosts in that location |
| S9-04 | Location ↔ proxy assignment | Proxy assigned to locations. A proxy serves multiple locations. `location_proxies` junction table |
| S9-05 | Content routing | Server returns nearest proxy URL based on host's location tag |
| S9-06 | Vue project setup | Vite + Vue 3 + TypeScript (strict) + Tailwind + Vue Router + TanStack Query + TanStack Table. `pnpm dev` runs |
| S9-07 | App shell layout | Sidebar navigation + top bar + main content area. Responsive. Keyboard shortcut `/` to focus search |
| S9-08 | Dashboard page | Host count by status, errata severity summary, recent task activity, content sync status |
| S9-09 | Host list page | Paginated table with search/filter bar. Columns: name, OS, IP, location, status, errata count. URL reflects search state |
| S9-10 | Host detail page | Facts, installed packages, applicable errata, content view/env, group memberships, activity log |

### Technical Tasks
- Location entity with `location_id` FK on hosts table
- Location-scoped queries: `WHERE location_id = $1` on host list endpoints
- Vue scaffolding: `pnpm create vite`, configure strict TypeScript, Tailwind, router, TanStack Query
- `api/client.ts`: fetch wrapper with base URL and API key header
- `api/types.ts`: TypeScript interfaces matching API responses
- `composables/useHosts.ts`: TanStack Query wrapper for host endpoints
- `components/shared/DataTable.vue`: generic wrapper around TanStack Table
- `components/shared/SearchBar.vue`: search input synced to URL query params
- Keyboard navigation: `j`/`k` on table rows, `Enter` to open detail

### Dependencies
- Sprint 1 (DB, host types)
- Sprint 3 (API endpoints)
- Sprint 5 (host registration sets location)

### Definition of Done
- Location CRUD works via API
- Host filter by location returns correct subset
- Vue project builds (`pnpm build`) with zero TypeScript errors
- Dashboard loads in <1s mock data
- Host list with search, filter, pagination works
- Keyboard navigation functional

---

## Sprint 10 — UI Completion & Integration

**Goal:** All remaining UI pages. Full integration testing. Production readiness.

### Stories

| ID | Story | Acceptance Criteria |
|----|-------|---------------------|
| S10-01 | Content repos page | Repo list with sync status, package count, last sync. Repo detail with package list |
| S10-02 | Content views page | CV list, create, publish, promote actions. CV detail: filter rules, version history |
| S10-03 | Lifecycle environments page | Visual environment DAG. Promotion actions inline. Drag-to-reorder |
| S10-04 | Errata page | Errata list filtered by severity. Errata detail with CVE list, affected hosts. "Apply to host" action |
| S10-05 | Activation keys page | Key list with usage stats. Key detail with distro-specific repo config. Create/edit form |
| S10-06 | Host groups page | Group list with member count. Group detail with member add/remove |
| S10-07 | Locations page | Location list with host count. Location detail with hosts and proxy assignments |
| S10-08 | Tasks page | Task list with status filter. Task detail with step progress, logs. Cancel/retry buttons |
| S10-09 | Settings page | API key management. Global config. Audit log |
| S10-10 | Composables for all resources | `useRepos`, `useContentViews`, `useEnvironments`, `useErrata`, `useKeys`, `useGroups`, `useLocations`, `useTasks` |
| S10-11 | Shared components | `StatusBadge`, `ConfirmDialog`, `EmptyState`, `Pagination` |
| S10-12 | Production build | `pnpm build` < 200KB gzipped. Lazy-load all routes. Prefetch on hover |

### Technical Tasks
- Route definitions for all pages (lazy-loaded)
- TanStack Query composables for each resource
- Environment DAG component: SVG or canvas visualization
- Task DAG visualization for fan-out tasks
- Error boundary component for API failures
- Loading skeleton components for perceived performance
- `pnpm typecheck` passes with strict mode, zero `any`
- ESLint configured with `@typescript-eslint`

### Dependencies
- Sprint 9 (Vue scaffold, app shell, dashboard, host pages)
- All previous server sprints (API endpoints for every resource)

### Definition of Done
- All 10 page sections functional
- Every list view has search, filter, pagination
- Keyboard navigation works everywhere
- `pnpm build` produces <200KB gzipped bundle
- Zero TypeScript strict errors
- Zero ESLint errors
- Content view publish/promote from UI triggers workflow task
- Errata list filters correctly
- Task cancel/retry from UI works end-to-end

---

## Sprint Summary

| Sprint | Server | UI | Key Deliverable |
|--------|--------|-----|-----------------|
| 1 | DB, types, config | — | Bootable server, migrations, domain model |
| 2 | CAS, sync, GC | — | Package storage with dedup |
| 3 | REST API, auth, search | — | Queryable API with pagination |
| 4 | Environments, CVs | — | O(1) content promotion |
| 5 | SSH pool, registration | — | Agentless host management |
| 6 | Keys, groups | — | Multi-distro provisioning tokens |
| 7 | Errata import, matching | — | Security advisory tracking |
| 8 | Task queue, DAG | — | Async workflow engine |
| 9 | Locations | Vue scaffold, dashboard, hosts | Location scoping + functional UI |
| 10 | Integration hardening | All pages, production build | Complete system |

---

## Quality Gate

Every sprint must pass this gate before merge:

```bash
#!/usr/bin/env bash
set -euo pipefail

echo "=== Quality Gate ==="

# 1. Compiles
echo "--- cargo check ---"
cargo check --workspace

# 2. Zero unwrap/expect anywhere
echo "--- unwrap audit ---"
HITS=$(rg '\.unwrap\(\)|\.expect\(' crates/ --no-heading -g '*.rs' | grep -v '// allow' || true)
if [ -n "$HITS" ]; then
  echo "FAIL: unwrap/expect found:"
  echo "$HITS"
  exit 1
fi

# 3. Lint
echo "--- clippy ---"
cargo clippy --workspace -- -D warnings

# 4. Unit tests
echo "--- unit tests ---"
SQLX_OFFLINE=true cargo test -p tpm-server --lib

# 5. Integration tests (requires DATABASE_URL)
echo "--- integration tests ---"
SQLX_OFFLINE=true cargo test -p tpm-server --tests -- --test-threads=1

echo "=== Gate passed ==="
```

Run from repo root. Integration tests require `DATABASE_URL` pointing at a reachable PostgreSQL 18 instance.
