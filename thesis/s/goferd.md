# Goferd / gofer

## Core Functionality
- Lightweight agent running on managed RHEL hosts
- Connects to Satellite via Qpid AMQP messaging bus
- Receives remote execution commands (package install/update, errata apply, script execution)
- Reports task status and results back to Satellite
- Heartbeat/keepalive mechanism

## Strengths
- Agent model enables push-based operations without SSH (useful in restricted networks)
- AMQP-based messaging is theoretically more scalable than SSH polling
- Small resource footprint on managed hosts (when working correctly)
- Supports disconnected/air-gapped operation via local job queue
- Works with pull-based content distribution (pulp-consumer)

## Weaknesses
- **Qpid dependency is a disaster**: Qpid AMQP is brittle; connection drops kill goferd; reconnection logic is unreliable; the Qpid broker crashes under load
- **Remote execution fails silently**: a goferd job can hang on a host for hours with no timeout; the Satellite side shows "running" forever
- **No idempotency**: if a package install task is sent twice, both run; no dedup, no state checking
- **Logging is useless**: goferd logs to syslog but messages are generic ("received task", "task complete") with no detail on *what* task or *what* result
- **Certificate management is manual**: goferd client certificates expire; expired certs cause silent disconnects; no auto-renewal
- **No offline capability**: if goferd loses connection, it stops processing; the job queue drains but there is no way to flush stuck jobs without restarting the service
- **Pulpcore consumer model was deprecated**: in Satellite 6.x, the pulp-consumer functionality is being phased out; goferd's primary purpose is eroding

## Necessity
**Disputable** — Push-based messaging is useful in theory for environments where SSH is blocked or hosts are behind NAT. In practice, most organizations use SSH-based Remote Execution (Rex) via Foreman, which does not require goferd. The agent adds a moving part, a certificate, and a message broker dependency for marginal benefit over SSH.

## Verdict
> "Goferd is the component nobody asked for and nobody can remove. It's the wisdom tooth of Satellite."
>
> — Reddit /r/linuxadmin

Goferd is a solution in search of a problem. The AMQP push model was designed for a world where SSH scalability was a concern — that world never really arrived. SSH connections are fast, multiplexed, and proven at Google/Meta scale. Goferd introduces an entire message broker (Qpid) plus agent daemon for a capability that SSH handles more reliably with less complexity. The public sysadmin consensus is clear: if you can use SSH-backed Remote Execution, you do. Goferd is a vestigial organ. A replacement project should skip agent push and use SSH + optional WebSocket for persistent connections where push is genuinely needed.
