# Stage 1: Content Store (CAS)

## Objective
Replace Pulp's content-addressable storage with a fast, concurrent Rust implementation. This is the foundation everything else builds on.

## Scope
- Content-addressable storage for RPM and Deb packages (metadata extraction)
- Package upload, download, deduplication by content hash
- Repository CRUD (create custom repos, import packages)
- Parallel sync from remote repos [rpm repos/ deb repos]
- Orphan detection and garbage collection
- PostgreSQL-backed metadata index (packages, repos, hash map)

## Out of Scope
- Lifecycle environments or content views (Stage 4)
- Errata import or matching (Stage 7)
- Client-side tooling (Stage 5)
- Any HTTP API beyond what the content store needs internally

## Key Decisions
- Rust implementation, no Python
- CAS layout: `$STORE/{algo}/{prefix}/{hash}.pkg` with PostgreSQL tracking
- Reference-counted blobs; GC marksweep on scheduled interval
- Concurrent downloads with resumable sync (HTTP Range Requests)
- Storage tiering: local NVMe as primary, S3-compatible as secondary (cold)

## Acceptance Criteria
- `cargo test` passes with >90% coverage on core CAS operations
- Upload 1000 duplicate packages → stored exactly once, refcount = 1000
- Parallel sync of 10 remote repos completes without deadlock or data loss
- GC reclaims space when all refs to a blob are removed
- Repository metadata can be queried via PostgreSQL directly (no API shim needed yet)
