# Stage 5: Host Registration & Agentless Management

## Objective
Implement SSH-based agentless host registration, fact collection, and remote execution. No agent binary — the server reaches hosts over SSH using existing infrastructure.

## Scope
- Server-side SSH-based registration flow: `tpm host register --key <token> --host <ip> --user root --ssh-key <path>`
- Fact collection over SSH: architecture, kernel, OS release, DMI info, network interfaces, installed packages
- Idempotent registration: register always means "apply desired state", no unregister/re-register dance
- Repo source generation: server pushes `.repo`/`.list`/`.sources` files over SSH for DNF/APT/Zypper
- Periodic fact refresh: scheduled SSH poll to update host inventory (configurable interval per host or global default)
- Host health check: SSH ping to determine liveness; server marks hosts unreachable after configurable threshold
- Server-side registration endpoint (host create/update, fact ingest)

## Out of Scope
- Client-side agent binary (eliminated — no `tpm-agent`)
- Activation key logic (Stage 6)
- Errata reporting from hosts (matching is server-side, Stage 7)
- Remote package installation or errata application (deferred to Stage 10 workflow integration)

## Key Decisions
- Fully agentless: the server connects to hosts over SSH using standard keys — no agent to install, manage, or break
- SSH access is a prerequisite: hosts must have SSH key-based access configured before registration
- Registration is idempotent: `register` always means "apply desired state"
- Auth: SSH key-based — the server holds private keys or uses an SSH agent; no custom auth protocol
- Fact collection runs via SSH command execution, output parsed server-side (structured JSON where possible, raw stdout fallback)
- Repo config is generated server-side and pushed over SSH (scp + remote apply), not fetched by a client
- Host liveness is determined by periodic SSH connectivity checks, not heartbeats
- SSH connection pooling: server maintains a pool of reusable SSH connections to avoid handshake overhead on repeated operations

## Acceptance Criteria
- `tpm host register --key <key> --host 10.0.0.5 --user root --ssh-key ~/.ssh/id_ed25519` completes in <5s
- Re-registering the same host updates the record (no "already registered" error)
- Fact collection over SSH returns architecture, OS, kernel, installed packages for RHEL, Debian, SUSE hosts
- DNF repo file, APT sources list, and Zypper repo file are generated and deployed to hosts over SSH
- Host facts in PostgreSQL are queryable immediately after registration
- Host unreachable over SSH → marked `unreachable` after configurable threshold (default: 3 failed checks)
- SSH connection pool handles 200 concurrent host connections without starvation
