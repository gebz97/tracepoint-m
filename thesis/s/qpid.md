# Qpid (qpidd / AMQP Broker)

## Core Functionality
- AMQP message broker for goferd/agent communication
- Routes remote execution jobs from Satellite to managed hosts
- Routes status updates and acknowledgements from hosts back to Satellite
- Maintains persistent connections to registered hosts

## Strengths
- AMQP 1.0 standard compliance (in theory)
- Persistent connections reduce SSH connection churn (in theory)
- TLS encryption for agent communication
- Message queuing provides delivery guarantees and retry

## Weaknesses
- **Qpid dispatch router is a crash-prone bottleneck**: the router dies under moderate load; restarts disconnect all goferd agents; agents do not auto-reconnect reliably
- **Memory leaks**: qpidd memory usage grows over days; no built-in restart/health-check policy
- **Authentication model is overly complex**: SSL certificates, SASL, and AMQP credentials interact in ways that are hard to debug; a misconfiguration manifests as silent host disconnection
- **No observability**: Qpid has no Prometheus metrics endpoint; the web management console is disabled in Satellite deployments; you have `qpid-stat` and nothing else
- **Single point of failure**: one Qpid broker per Satellite; if it goes down, all agent communication stops
- **Latency overhead**: every remote execution job passes through an AMQP broker, adding hundreds of milliseconds to each task for no clear benefit
- **Troubleshooting is impossible**: Qpid logs are cryptic; connection drops appear as "connection closed" with no reason code
- **Qpid project is in maintenance mode**: Apache Qpid is not a thriving open-source project; innovation has stalled

## Necessity
**Completely unnecessary** — The AMQP broker exists solely to support goferd push communication. SSH-based remote execution (Foreman Remote Execution) does not use Qpid and is preferred by every sysadmin who has a choice. Qpid adds a message broker, a new protocol, a new auth model, and a new failure mode for zero benefit over SSH.

## Verdict
> "Qpid is the appendix of Satellite. It does nothing, causes nothing but pain, but somehow nobody has removed it."
>
> — Hacker News comment

Qpid is architectural debt. It was introduced for the agent push model that most organizations do not use and that Red Hat themselves have deprecated in favor of SSH-based execution. Every minute spent debugging Qpid connection drops, certificate mismatches, or memory exhaustion is a minute that could have been spent on literally anything else. Qpid should not exist in a modern infrastructure management platform. If push-based communication is needed, use WebSocket with a lightweight Rust server — one binary, no message broker, 10 MB RAM.
