# Stage 5: Client Registration Tool

## Objective
Build a lightweight client agent that registers hosts with the server, configures package manager sources, and reports facts. Must support DNF, APT, and Zypper.

## Scope
- Single binary agent (`tpm-agent`) that detects package manager at runtime
- Registration: `tpm-agent register --server <url> --key <token>` — idempotent (register-or-update)
- Repo source generation: writes `.repo`/`.list`/`.repo` files for DNF/APT/Zypper
- Fact reporting: architecture, kernel, OS release, DMI info, network interfaces, installed packages
- Periodic heartbeat with fact update (configurable interval)
- Short-lived TLS certs or tokens with auto-renewal
- Server-side registration endpoint (host create/update, fact ingest)

## Out of Scope
- Activation key logic (Stage 6)
- Errata reporting from the agent (matching is server-side, Stage 7)
- Package installation or remote execution (deferred)

## Key Decisions
- Agent is optional — SSH-based fact collection is the default path
- Registration is idempotent: `register` always means "apply desired state"
- Auth: token-based with server-issued bearer tokens; renewed on heartbeat
- Package manager detection at startup, pluggable backend trait
- Repo config is generated client-side from a compact server response (not inline in the token)
- Facts reported as a structured JSON payload, not key-value soup
- Heartbeat doubles as keepalive — server marks hosts stale after N missed heartbeats

## Acceptance Criteria
- `tpm-agent register --key <key>` completes in <2s on RHEL, Debian, SUSE
- Re-registering the same host updates the record (no "already registered" error)
- DNF repo file, APT sources list, and Zypper repo file are generated correctly for each distro
- Host facts in PostgreSQL are queryable immediately after registration
- Missed heartbeat → host marked `stale` after configurable timeout
- Agent binary is <5MB statically linked
