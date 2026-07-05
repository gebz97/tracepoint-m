# PostgreSQL (in Satellite)

## Core Functionality
- Primary database for all Satellite components (Foreman, Katello, Candlepin, Pulp)
- Stores host inventory, content metadata, subscription data, task state, audit logs, RBAC configuration
- Houses the Candlepin database for subscription/entitlement state
- Stores Pulp task state (though Pulp v3 uses its own DB connection)

## Strengths
- PostgreSQL is a robust, proven RDBMS; it handles 10k+ host inventories well
- Streaming replication support for high-availability configurations
- `pg_stat_statements` and `pg_stat_activity` are available for performance debugging
- Vacuum/analyze automation keeps query plans sane (when configured)
- Satellite-specific schema is well-indexed for the most common queries
- No corruption-prone embedded databases (SQLite, BDB) — proper server-grade storage

## Weaknesses
- **Satellite does not ship with sane PostgreSQL defaults**: `shared_buffers`, `work_mem`, and `maintenance_work_mem` are set too low for production workloads; tuning is left to the sysadmin
- **No HA configuration is delivered out of the box**: the satellite-installer only deploys single-node PostgreSQL; HA requires manual Patroni/repmgr setup, which is undocumented
- **Foreman queries are inefficient**: ORM-generated queries (Rails ActiveRecord) produce N+1 patterns; host listing queries can take 10+ seconds on 10k hosts
- **Pulp v2 used MongoDB — the migration to PostgreSQL was traumatic**: organizations that ran Satellite 6.0–6.2 with Pulp v2 had Mongo corruption; the migration to Pulp v3 + PostgreSQL was not smooth
- **PostgreSQL version upgrades are a separate nightmare**: Satellite upgrades often require PostgreSQL major version upgrades (9.6 → 10 → 12 → 13); these are manual, downtime-heavy operations
- **Candlepin database can grow unbounded**: subscription event log is never pruned; can reach 50GB+ with no built-in retention policy
- **Katello's database migrations on version upgrade can take hours**: `katello-upgrade` triggers DB migrations that lock tables; Satellite is effectively down during this window
- **No connection pooling configured by default**: Satellite runs 4–5 separate services that each maintain their own PostgreSQL connection pool; total connections can exceed `max_connections` under load

## Necessity
**Necessary** — PostgreSQL is the right database for this workload (relational, ACID, proven at scale). The problem is not PostgreSQL — it's how Satellite *uses* it. Satellite's bad SQL, untuned configuration, and lack of connection pooling are the issues.

## Verdict
> "PostgreSQL is the only part of Satellite that does its job quietly. Then Satellite lights it on fire."
>
> — IRC #theforeman

PostgreSQL itself is excellent. The criticism belongs to Satellite's usage patterns: Rails N+1 queries, untuned defaults, missing connection pooling, and schema migrations that take hours. The DB is a silent victim of Satellites's architecture. If you build a replacement, use an appropriate database (SQLite for single-node, SurrealDB or PostgreSQL for HA), instrument it with proper query analysis from day one, and never let an ORM generate your production queries.
