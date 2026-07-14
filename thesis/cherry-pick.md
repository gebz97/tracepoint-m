# Cherry-Picking: What Satellite Got Right

Design features from Red Hat Satellite worth preserving, annotated with decisions and open questions for the new product.

---

## 1. Content-Addressable Storage (CAS) for Packages

**Source:** Pulp

**Why it's good:** Storing packages by content hash means identical packages across different repos and versions are stored exactly once. Deduplication is inherent at the storage layer.

**What Satellite did wrong:** Python runtime was slow and memory-hungry. Orphan GC was leaky — blobs accumulated unboundedly. Sync was single-threaded. No storage tiering.

**Decision:** KEEP. CAS is the right model. The only bottleneck was Pulp's performance — a Rust rewrite of the content store solves that.

**Open questions:**
- Sync concurrency model (per-repo parallelism?)
- Orphan detection and GC strategy
- Storage tiering (fast local vs. slow object store)
- PostgreSQL integration for content metadata

---

## 2. Lifecycle Environments with Content Promotion

**Source:** Katello

**Why it's good:** The environment model (Library → Dev → QA → Staging → Prod) maps directly to how enterprises think about change control. Promoting a content view through environments is analogous to promoting a build through CI/CD.

**What Satellite did wrong:** Content views were copies, not references. Publishing meant copying every RPM — took hours. Composite views compounded the problem. Incremental updates were fragile.

**Decision:** KEEP. Useful concept, but needs heavy optimization and redesign. Promotion must be cheap.

**Open questions:**
- Content views as thin references (pointers) vs. copies — how to implement without Pulp's overhead?
- Composite views — how to make union operations reliable?
- Incremental promotion model — what changesets look like
- PostgreSQL schema for versioned content view state
- Rollback mechanics

---

## 3. Activation Keys

**Source:** Katello

**Why it's good:** An activation key bundles (content view + environment + host configuration) into a single token. Register a host with one key and it gets everything it needs.

**What Satellite did wrong:** Keys were DB records with foreign keys — resolved at registration time against multiple tables. Override system (override subscriptions, override content, product content overrides) was a three-headed maze. RHEL-only.

**Decision:** KEEP BUT RECONSIDER. Must support multiple distro families (RPM-based and Deb-based). The single-token UX is worth preserving but the data model needs to be distro-agnostic.

**Open questions:**
- Token format — self-contained (JWT-like) vs. server-resolved reference?
- How does a key express distro-specific configuration (RHEL repos vs. Debian suites vs. SUSE repos)?
- Override model: how to handle overrides without creating the three-headed maze again?
- Key lifecycle: rotation, revocation, expiry
- Relationship to host registration flow

---

## 4. Smart Proxy (Edge Proxy) Architecture

**Source:** Smart Proxy / Capsule

**Why it's good:** Offloading content distribution and network-local services to edge proxies that are close to the target datacenters is architecturally sound.

**What Satellite did wrong:** Proxy registration was fragile (certificate hell). Proxies failed when the central server was down. Version-locked to Satellite. Plugin ecosystem inconsistent.

**Decision:** KEEP. The concept is right but the implementation needs a full redesign.

**Open questions:**
- Proxy ↔ server communication protocol
- Content caching model: full mirror, LRU subset, or on-demand fetch?
- Proxy independence when the central server is unreachable
- How does a proxy register and authenticate?
- What services does the proxy run vs. delegate back to the server?
- How does the server monitor proxy health?

---

## 5. Host Groups and Host Collections

**Source:** Foreman / Katello

**Why it's good:** Grouping hosts for bulk operations (errata apply, package install, config change) is necessary at scale. The concept is sound.

**What Satellite did wrong:** Two separate concepts (host groups vs. host collections) with overlapping functionality. Parameter inheritance was complex and underdocumented. Rails ORM produced N+1 queries.

**Decision:** RECONSIDER FROM SCRATCH. The current approach is confusing as fuck. Parameters are not part of this tool — that's configuration management territory. Groups exist purely for bulk operations (errata apply, package actions, script execution).

**Open questions:**
- One grouping concept or two? If one, what are the semantics?
- Static groups (explicit membership) vs. dynamic groups (label/fact-based membership)?
- Group nesting — does it exist at all?
- PostgreSQL representation: how to query "all hosts in group X" efficiently?

---

## 6. Errata Management

**Source:** Katello

**Why it's good:** Import security advisories, match against installed packages, see exactly which hosts need which patches. Genuinely useful.

**What Satellite did wrong:** Import was fragile and failed silently. Per-host caches went stale. Matching was slow for large fleets. No alerting on critical errata.

**Decision:** KEEP. Good concept, design needs to be worked out.

**Open questions:**
- Errata sources: Red Hat OVAL, Ubuntu USN, OSV.dev, NVD, SUSE OVAL, vendor feeds
- Matching strategy: server-side materialized view vs. computed on query?
- How to keep matching fast without per-host caches that go stale
- Alerting/webhook model for critical severity
- Multi-distro: how does a single errata entry map to different package formats (RPM vs. deb vs. RPM on SUSE)?
- PostgreSQL schema for errata metadata and host-package matching

---

## 7. Multi-Location Tenancy

**Source:** Foreman / Satellite

**Why it's good:** Partitioning infrastructure by datacenter/AZ is a real requirement for multi-site deployments.

**What Satellite did wrong:** Had both orgs and locations with leaky isolation between them. The two-dimensional model was overengineered and confusing.

**Decision:** SCALE DOWN. Multi-org is overkill. Multi-location (datacenters, AZs, regions) only. Locations are a placement/label dimension, not an ownership boundary.

**Open questions:**
- What does a location scope? (hosts, content views, activation keys, everything?)
- Are locations hierarchical (region → datacenter → rack)?
- Can a host belong to more than one location?
- Can resources be shared across locations? How?
- How does location affect content distribution (routing to the nearest content source)?

---

## 8. API-First Design

**Source:** Foreman / Katello / Candlepin APIs

**Why it's good:** Every operation has an API counterpart. Coverage is comprehensive. This is table stakes.

**What Satellite did wrong:** Three separate APIs with different auth, error formats, pagination, and search syntax. Slow responses. Useless error messages (no request IDs, no correlation). No webhooks.

**Decision:** KEEP. API-first is the way to go, with tight PostgreSQL integration. Strategy needs to be planned.

**Open questions:**
- Unified API or separated by domain (content vs. host vs. errata)?
- Protocol: gRPC, REST, or both?
- Error format: what does a useful error look like? (request ID, error code, human message, suggestion)
- Pagination model: cursor-based or offset-based?
- Search query language — one syntax across all resources?
- How does the API map to PostgreSQL queries efficiently (avoid N+1, use CTEs, materialized views)?
- Webhooks / event stream for state changes
- API versioning strategy
- Rate limiting and per-key scoping

---

## 9. Host Registration (Agentless, SSH-Based)

**Source:** subscription-manager

**Why it's good:** A registration flow that handles auth, repo configuration, and fact reporting is necessary for host lifecycle management.

**What Satellite did wrong:** RHEL-only. Slow and fragile — failed on DNS, proxy, clock skew, server 500 with useless errors. Not idempotent. Cert renewal opaque. Required a client agent (subscription-manager, goferd) that had to be installed, managed, and debugged on every host.

**Decision:** REDESIGN. No agent binary. The server reaches hosts over SSH — fact collection, repo configuration, and registration are all performed server-side via SSH command execution. Hosts only need SSH key-based access, which is already standard infrastructure. This eliminates the agent as a failure mode entirely.

**Open questions:**
- SSH connection pooling: how to maintain persistent connections across 200+ hosts without exhausting file descriptors?
- Registration payload: what does the server send vs. what does it discover over SSH?
- Auth model: SSH key-based only, or support for jump hosts/bastions?
- Fact collection: structured command output (JSON) vs. parsing raw stdout?
- Idempotent registration: register = apply desired state, no unregister/re-register
- Error reporting: how does the server surface SSH connection failures with useful diagnostics?
- Host reachability: how does the server detect and mark hosts as unreachable?

---

## 10. Workflow Engine for Multi-Step Operations

**Source:** Dynflow

**What Satellite did wrong:** Single-queue single-worker — one long task blocked everything. Cancellation didn't work. No timeouts — hung tasks ran forever. Redis was another dependency.

**Decision:** DYNFLOW'S APPROACH IS DEAD ON ARRIVAL. The entire task engine model needs to be redesigned from the ground up. The workflow engine strategy (Dynflow's plan→run→finalize) needs fundamental reconsideration.

**Open questions:** (everything is open — starting from zero)
- What's the concurrency model? Multiple queues with different priorities?
- State storage: PostgreSQL-native (LISTEN/NOTIFY, advisory locks, SKIP LOCKED)?
- How are long-running vs. short-running tasks separated?
- How does cancellation actually work (forced SIGKILL with timeout)?
- Crash recovery: what does "resume after restart" look like in PostgreSQL?
- Task DAG: are tasks linear pipelines or directed acyclic graphs with fan-out?
- Rollback model: is rollback a first-class concept?
- Observability: OpenTelemetry spans per step? Webhook on state transitions?
- How does this integrate with PostgreSQL without an external queue broker?

---

## 11. Task Persistence on Restart

*(Merged into Workflow Engine above — part of the same system.)*

**Decision:** Part of the workflow engine redesign. Crash-consistent state in PostgreSQL. No Redis. No split state.

---

## ~~12. Bare-Metal / Virtual Provisioning~~

**Source:** Foreman

**Decision:** NOT IN SCOPE. PXE/kickstart/preseed provisioning is used by maybe 0.1% of sysadmins. Idiotic to include in a tool like this. Skip entirely. Focus on managing already-deployed infrastructure.
