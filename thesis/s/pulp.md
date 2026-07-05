# Pulp

## Core Functionality
- Content repository management: mirror RPM/deb repos, create custom repos, manage package uploads
- Content-addressable storage (CAS) of packages
- Repository sync, publish, and distribution
- Provides the REST API for content operations consumed by Katello

## Strengths
- CAS storage model is architecturally sound — deduplicates content naturally
- Flexible plugin architecture supports RPM, Deb, Python, Container, OSTree, etc.
- Content distribution via HTTP is efficient; works well with reverse proxies
- `pulp admin` CLI is more usable than Hammer in some edge cases
- Content app (pulpcore) is a meaningful improvement over the old v2 Mongo-based design

## Weaknesses
- Single-threaded sync is agonizingly slow for organizations with 50+ repos
- `pulpcore` still suffers from memory growth under load; no built-in GC for orphan files
- `/var/lib/pulp` grows unbounded; there is no warning before disk fills up
- Tasks hang silently; there is no reliable way to kill a stuck sync without restarting services
- Upgrade path (v2 → v3) was traumatic and broke every deployment that used it
- Group permission model is confusing and doesn't map cleanly to Katello orgs
- No native incremental sync for RPMs; every full sync recalculates everything

## Necessity
**Necessary** — Some content management backend is absolutely needed to mirror, version, and distribute RPM/deb content at scale. Pulp solves a real problem that nothing else in the open-source ecosystem addresses as comprehensively (Uyuni is the closest competitor but has its own problems).

## Verdict
> "Pulp is that one coworker who's brilliant at their job but also somehow always on fire."
>
> — r/redhat sysadmin

Pulp's *idea* is necessary. Its implementation is a resource-hungry legacy that the community tolerates because there is no alternative. The v3 rewrite was necessary but the damage from v2 (Mongo, broken upgrades) permanently poisoned sysadmin trust. The CAS model is genuinely good; the runtime cost and operational fragility are not. A Rust-native content daemon with the same CAS model but without the Python overhead, memory leaks, and synchronous task model would be a day-1 upgrade.
