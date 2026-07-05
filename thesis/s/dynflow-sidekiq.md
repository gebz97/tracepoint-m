# Dynflow / Sidekiq (Task System)

## Core Functionality
- Asynchronous task execution for Satellite operations
- Dynflow: Ruby-based workflow engine for multi-step tasks (content view publish, repo sync, host groups operations)
- Sidekiq: Redis-backed background job processor for smaller tasks
- Task state persistence in PostgreSQL (Dynflow) and Redis (Sidekiq)
- Task planning, execution, and cleanup phases
- Task dependency resolution and rollback support

## Strengths
- Dynflow's workflow model (plan → run → finalize) is genuinely well-designed for multi-step operations
- Task graph visualization in the UI shows task dependencies and state
- Automatic task cleanup after configurable retention
- Sidekiq handles simple background jobs efficiently
- Task resumption on service restart (Dynflow persists state)
- Dynflow allows tasks to be paused, resumed, or cancelled (in theory)

## Weaknesses
- **Dynflow tasks block the entire queue**: one running content view publish blocks all other tasks (including host registration, repository sync, errata import) — it's effectively a single-queue, single-worker system
- **Cancelling a task does not work**: hitting "cancel" in the UI sends the signal but the worker process ignores it; stuck tasks remain stuck until the worker process is killed
- **No task prioritization**: a "list hosts" API call can be queued behind a 3-hour content view publish
- **Task state can diverge from reality**: Dynflow says "running" but the actual sync process died hours ago; task never updates
- **Sidekiq memory leaks**: Sidekiq worker memory grows over days; causes OOM kills
- **Redis is yet another dependency**: adds a new database, new failure mode, and new operational surface (backup, replication, persistence)
- **No built-in task timeout**: a repo sync that hangs due to network issues shows "running" for days; no automatic timeout
- **Task cleanup can fail**: old Dynflow plans accumulate; cleanup task itself can crash, leaving tens of thousands of zombie task records
- **No external monitoring integration**: task failure does not emit a Prometheus metric, webhook, or SNMP trap; must poll the API

## Necessity
**Necessary (concept)** — An async task system is essential for a platform that handles long-running operations (repo sync, content view publish, bulk host operations). Dynflow's specific implementation is not necessary.

## Verdict
> "Dynflow is how Satellite tasks go to die, but nobody tells them they're dead."
>
> — Spiceworks sysadmin

The Dynflow/Sidekiq combo is a classic case of "right idea, wrong runtime." The workflow model (plan → run → finalize) is genuinely good design. But running it on Ruby with Redis and PostgreSQL as a single-queue, single-worker system means that one slow task brings the entire Satellite to a halt. A modern async task engine should: (1) use a persistent work queue with real concurrency (tokio/async-std), (2) support task timeouts with forced cancellation, (3) isolate long-running and short-running tasks into separate queues, (4) emit OpenTelemetry spans for every task step, and (5) expose webhooks on task state transitions. No Redis, no Ruby, no single-queue bottlenecks.
