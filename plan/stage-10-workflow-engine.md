# Stage 10: Workflow Engine

## Objective
Design and implement a PostgreSQL-native async task engine for long-running operations (content sync, bulk actions, errata import). No Redis, no external queue. Concurrency: multiple queues with different priorities, forced cancellation, crash-recoverable state.

## Scope
- Task queue system backed entirely by PostgreSQL (SKIP LOCKED, LISTEN/NOTIFY)
- Multiple queues: fast queue (host lookups, errata checks), slow queue (content sync, bulk actions)
- Task lifecycle: queued → running → completed | failed | cancelled
- Forced cancellation: cancel signal + configurable grace period → SIGKILL to worker
- Task timeouts: per-task-type configurable timeout; timed-out tasks are force-cancelled
- Crash recovery: tasks in `running` state on server restart are detected and re-enqueued
- Workflow DAG: tasks with dependencies (fan-out to N hosts, collect results)
- Webhook on state transitions: task queued → running → completed/failed
- OpenTelemetry tracing: spans for each step, persisted alongside task state

## Out of Scope
- Complex retry logic (v1 is linear retry with max_attempts config)
- External queue protocol compatibility (no AMQP, no Kafka, no Redis)
- Inter-node task distribution (single-server v1; HA later)

## Key Decisions
- PostgreSQL as the queue: `SELECT ... FROM tasks WHERE status = 'queued' ORDER BY priority, created_at FOR UPDATE SKIP LOCKED LIMIT 1`
- `LISTEN`/`NOTIFY` for waking idle workers when new tasks are enqueued — no polling
- Separate worker pools: `fast_workers` (4 tokio tasks) and `slow_workers` (2 tokio tasks) — no single-queue blocking
- Cancellation: UPDATE task SET status = 'cancelling' → worker picks it up on next heartbeat → kills the tokio task → UPDATE status = 'cancelled'
- Timeouts: tokio::time::timeout wrapping each task step execution
- Crash recovery: on startup, UPDATE tasks SET status = 'queued' WHERE status = 'running' (crash-detect via process ID or heartbeat)
- DAG: tasks table has `parent_task_id` and `depends_on` (array of task IDs). Workers evaluate dependencies before starting
- OpenTelemetry: each task step creates a span. Spans stored in a `task_spans` table, queryable

## Acceptance Criteria
- Enqueue 1000 fast tasks + 1 slow task → fast tasks complete before the slow task blocks anything
- Cancel a running task → task transitions to `cancelled` within the grace period
- Task timeout (set to 5s) → task auto-cancels after 5s
- Simulate server crash mid-task → on restart, orphaned task is re-enqueued and completes
- Enqueue a task via NOTIFY → worker picks it up in <100ms without polling
- DAG task: fan-out to 50 hosts → all 50 subtasks execute in parallel; failure in 1 does not block the other 49
