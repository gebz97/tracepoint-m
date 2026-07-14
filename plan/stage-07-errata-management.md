# Stage 7: Errata Management

## Objective
Import security advisories from multiple sources, match against host package inventories, and report which hosts need which patches. Server-side matching, no per-host caches.

## Scope
- Errata source ingestion: Red Hat OVAL, Ubuntu USN, OSV.dev, NVD, SUSE OVAL
- Errata record storage in PostgreSQL (CVE ID, severity, description, affected packages, fixed versions)
- Errata-to-package matching via materialized view: `(erratum.ref → package NEVRA → host installed packages)`
- Per-host applicable errata query (computed on demand, not stored per-host)
- Errata dashboard: list errata by severity, count of affected hosts
- Webhook notification on new critical errata
- Errata as content view filter criteria (include errata up to date X, exclude errata after date Y)

## Out of Scope
- Applying errata (delegated to remote execution / Ansible — Stage 9 or later)
- Host-side errata reporting (matching is server-side; installed package inventory collected over SSH)

## Key Decisions
- Matching is server-side via a refreshable materialized view, not per-host cache rows
- Materialized view: `SELECT host_id, erratum_id FROM hosts h JOIN installed_packages ip ... JOIN errata_packages ep ...` — refreshed on errata import or package fact update
- Stale cache problem solved by design: the materialized view IS the source of truth, not a shadow copy
- Errata sources are pluggable: trait `ErrataSource { fn fetch(...) → Vec<Erratum> }` per vendor
- Import is idempotent: re-importing the same errata updates existing records (never duplicates)
- Webhook delivery uses a retry queue (PostgreSQL-backed, not Redis)

## Acceptance Criteria
- Ingest Red Hat OVAL for RHEL 8 → errata in PostgreSQL, queryable
- Ingest Ubuntu USN for 22.04 → errata in PostgreSQL, same schema
- Host with `openssl-1.1.1` installed → matched against CVE-2023-xxxx → shows as applicable
- `tpm errata list --severity critical` returns critical errata with host counts in <1s for 10k hosts
- New critical errata import triggers webhook POST to configured URL
- Materialized view refresh completes in <30s for 100k hosts, 50k errata
