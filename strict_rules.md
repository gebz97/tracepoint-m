# Strict Rules

All code in this project must follow these rules without exception.

---

## Zero Unwrap Policy

**ANY call containing "unwrap" in the name is forbidden, everywhere, tests included.**

Banned: `.unwrap()`, `.expect()`, `.unwrap_or()`, `.unwrap_or_else()`, `.unwrap_or_default()`, `.unwrap_or_exit()`, `.expect_err()`

This applies to all `.rs` files under `crates/` — both `src/` and `tests/`.

Use `match`, `if let`, or `?` operator instead. Return `Result` from functions that can fail.

---

## No Manual Dependencies

Do not add crates to `Cargo.toml` without explicit approval. Every dependency must be justified — consider whether the functionality can be implemented with what's already in the project or the standard library.

---

## Stay Inside the Project

Never access, read, or reference files outside the project directory. No reading system files, no `~/.cargo/`, no `/etc/`, nothing outside the workspace root. If you need info about a dependency's API, use `cargo doc` or the crate's docs.

---

## No sudo

Never use `sudo` anywhere — in code, scripts, tests, or documentation. If the operation requires root, it must be explicitly documented and the user runs it themselves.

---

## No gRPC

REST/HTTP only. No gRPC, no protobuf, no proto files. Ever.

---

## No Agent Binary

Agentless SSH-based host management. There is no `tpm-agent`. The server reaches hosts over SSH.

---

## PostgreSQL 18 Minimum

Not 16, not 17. PostgreSQL 18+.

---

## No External Dependencies at Runtime

PostgreSQL and OpenBao binaries are bundled inside the archive image. The server has no runtime dependencies beyond the OS.

---

## Archive Image Layout

Distribution is a tarball. Everything is inside it — server binary, PG, OpenBao. Layout:

```
tpm-<version>/
├── bin/tpm-server
├── pg/
│   ├── bin/pg_ctl, pg_isready, psql, ...
│   └── lib/
├── bao/
│   └── bin/bao
├── configs/       (template files, bundled but not used at runtime)
└── README
```

At runtime the binary creates:
```
data/             (PG data, CAS store, OpenBao state)
config/           (generated config.yaml, SSH keys)
log/              (PG logs, server logs)
```

No `yum install`, no `dnf install`, no fetching from remote repos. No RPMs. Everything needed is in the tarball.

## No Installer Script

There is no `install.sh`. The `tpm-server` binary handles everything:

- `tpm-server init` — first-run: creates directories, generates config/SSH keys, initializes PG, creates database/user
- `tpm-server migrate` — runs pending DB migrations (also runs automatically on start)
- `tpm-server start` — starts the server (auto-migrates first)
- `tpm-server stop` — sends SIGTERM to the running server (via PID file)

Usage: `tar xzf tpm-1.0.0.tar.gz -C /opt/tpm && /opt/tpm/bin/tpm-server init`

---

## Relative Paths in Config

All paths in config files are relative to the bundle root. No hardcoded absolute paths. Use `data/cas`, `config/ssh_host_key`, etc.

The server resolves paths relative to where the binary is located.

---

## Quality Gate Per Sprint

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
SQLX_OFFLINE=true cargo clippy --workspace -- -D warnings

# 4. Unit tests
echo "--- unit tests ---"
SQLX_OFFLINE=true cargo test -p tpm-server --lib

# 5. Integration tests (requires DATABASE_URL)
echo "--- integration tests ---"
SQLX_OFFLINE=true cargo test -p tpm-server --tests -- --test-threads=1

echo "=== Gate passed ==="
```

Run from repo root. Integration tests require `DATABASE_URL` pointing at a reachable PostgreSQL 18 instance.

---

## Sprint Plan Review Required

Before starting work on a sprint AND before marking a sprint complete, review the sprint plan and verify every item is implemented. No moving to a subsequent sprint until all items in the current sprint are done and verified.

---

## Integration Tests: --test-threads=1

Integration tests share one database. They MUST run with `--test-threads=1` to avoid DDL races. Never run them in parallel.

---

## SQLX_OFFLINE=true

Always set `SQLX_OFFLINE=true` for builds and tests. There is no `.sqlx` cache directory. The `sqlx::migrate!()` macro fails audit without it.

---

## Clippy Clean

Zero clippy warnings. Use `SQLX_OFFLINE=true cargo clippy --workspace -- -D warnings`.

If a clippy lint conflicts with the zero-unwrap policy (e.g., `manual_unwrap_or`), suppress it at the crate level in `lib.rs`:
```rust
#![allow(clippy::manual_unwrap_or, clippy::manual_unwrap_or_default, clippy::collapsible_if)]
```

---

## No Comments in Code

Do not add comments to code unless explicitly asked.

---

## Use Existing Libraries

Check what the project already uses before adding new dependencies. Follow existing patterns. Never assume a library is available.

---

## SeaORM Entities + Raw sqlx

Entities use SeaORM derive macros. Migrations use raw sqlx. `AppState.db` is `sea_orm::DatabaseConnection`, not raw `sqlx::PgPool`.

---

## ip_address is VARCHAR(45)

NOT `INET`. SeaORM cannot send text to `INET` columns. The column is `VARCHAR(45)` to support both IPv4 and IPv6.

---

## Test DB Credentials

```
postgresql://tpm:tpm@pg.gebz.local:5018/tpm
```

Stored in `.env` (gitignored). Integration tests read `DATABASE_URL` from environment.

---

## Modular Monolith

Modules live inside `tpm-server`, not separate crates. `AppState` with `Clone` wraps `Arc<Config>` + `DatabaseConnection`.

---

## No Hardcoded Paths in Config

Config files use relative paths. No `/var/lib/tpm` or similar. Paths resolve relative to the bundle root.

---

## Init Must Be Idempotent

Running `tpm-server init` multiple times must not break anything. Skip if already initialized.

---

## Error Responses

JSON format:
```json
{ "error": { "code": 404, "message": "not found" } }
```

---

## Pagination

Offset-based: `?page=1&per_page=50`. Response includes `total_count`, `page`, `per_page`.

```json
{
  "items": [...],
  "total_count": 150,
  "page": 1,
  "per_page": 50
}
```

---

## Search/Filter Query Syntax

Single syntax across all list endpoints:
- `?search=key=value` — exact match
- `?search=key~value` — contains/like
- `?search=key!=value` — not equal
- Comma-separated: `?search=name~web,os=rhel8,location=dc-east`

---

## API Key Auth

`X-API-Key` header. Keys stored in `api_keys` table (hashed). Valid → 200, missing → 401, invalid → 403.

---

## No Rate Limiting

The server should be fast enough. If it's not, fix the queries, not the client.

---

## No Application-Level Caching

PostgreSQL is the source of truth. No Redis, no Memcached, no in-memory caches for business data.

---

## Content Views Are Pointer Swaps

Promoting a content view = single `UPDATE` to swap a pointer. Not a copy. O(1), not O(n).

---

## PostgreSQL-Native Task Queue

No Redis, no external broker. `SELECT ... FOR UPDATE SKIP LOCKED`. LISTEN/NOTIFY for wake-up.

---

## Structured Logging

tracing-subscriber with env-filter, JSON output. Every request logged with method, path, status, duration.

---

## Rolling Score

Starts at 100. Each strict rule violation deducts 5 points. If the score drops below 75, the entire sprint is scrapped and restarted. Log every violation with the rule broken and what went wrong so it can be avoided in subsequent runs.
