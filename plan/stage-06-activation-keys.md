# Stage 6: Activation Keys

## Objective
Design and implement multi-distro activation keys that bundle content view, environment, and host configuration into a single token usable across DNF, APT, and Zypper targets.

## Scope
- Activation key CRUD (create, list, show, update, revoke)
- Key binds: content view, lifecycle environment, repo set enable/disable, host labels
- Multi-distro support: key expresses different repo config per distro family
- Registration endpoint that resolves a key and provisions the host record
- Key expiry, max-uses, and revocation
- Audit log of key usage

## Out of Scope
- Subscription/entitlement concepts (this tool doesn't do licensing)
- Override maze (Satellite had three override systems — avoiding that entirely)

## Key Decisions
- Keys are server-side records with a compact token reference — not self-contained JWTs (the server resolves)
- Multi-distro: key contains a `distro_map` field mapping `(os_family, version)` → repo sets to enable
- No override stacking — one key, one configuration. If you need different config, issue a different key
- Key format: `TPM-{org}-{uuid}` — opaque to the client
- Server-side resolution is a single query: `SELECT * FROM activation_keys WHERE token = $1`
- Key usage logging is an append-only table, no update-in-place counters (avoids contention)

## Acceptance Criteria
- Create activation key binding content view `cv-prod` + environment `prod` + repo set `rhel-8-base`
- Register a RHEL 8 host with the key → host gets `cv-prod` env, `rhel-8-base` repo enabled
- Register an Ubuntu 22.04 host with a different key → host gets appropriate apt sources
- Expired key returns 403; revoked key returns 401
- Key usage audit shows timestamp, host ID, and resolved config for each use
