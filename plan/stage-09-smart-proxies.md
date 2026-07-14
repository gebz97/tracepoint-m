# Stage 9: Smart Proxies

## Objective
Design and implement edge proxies for content distribution to multiple datacenters. Proxies cache content locally, report health, and operate independently if the central server is unreachable.

## Scope
- Proxy binary (lightweight, single binary, no plugin language runtime)
- Proxy ←→ server mTLS communication with automatic cert rotation
- Content caching: CAS subset pulled on demand (not full mirror)
- Proxy registration and health reporting via REST (periodic HTTP POST)
- Independent operation: proxy serves cached content if the server is unreachable
- Server-side proxy health dashboard and alerting
- Content routing: hosts directed to nearest proxy based on location

## Out of Scope
- DHCP/DNS/TFTP proxy services (this isn't a provisioning tool)
- Full content mirroring (proxies cache on-demand, not pre-seeded)
- Multi-hop proxy chains (beyond the scope of v1)

## Key Decisions
- Proxy is a single Rust binary, not a collection of Ruby plugins
- Content caching: pull-through cache — first request fetches from the server, subsequent requests served locally. LRU eviction with configurable max disk usage
- Proxy ↔ server: REST/HTTP with mTLS. Proxy polls server for health, fetches content via HTTP GET
- Proxy independence: if the server is unreachable, the proxy serves cached content and queues requests for reconnection. No full-provisioning dependency on the server
- Proxy registration: outbound connection to the server with a pre-shared bootstrap token. Server issues short-lived mTLS certs after registration
- Content routing: server returns the nearest proxy URL based on the host's location tag
- No Smart Proxy version lock — proxy and server can be on different minor versions within the same major

## Acceptance Criteria
- Deploy proxy in `dc-east` → proxy registers with the server automatically
- Host in `dc-east` requests a package → proxy serves it from cache (after initial fetch)
- Take the central server offline → proxy continues serving cached packages to hosts
- Proxy reports CPU, memory, disk, cache hit ratio to the server every 30s
- Server shows proxy online/offline status and alerts if a proxy misses 3 consecutive heartbeats
- New content request to proxy with empty cache → proxy fetches from server, caches, serves to host
