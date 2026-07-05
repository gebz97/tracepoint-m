# Smart Proxy (Capsule)

## Core Functionality
- Remote Satellite proxy for network-adjacent services (DHCP, DNS, TFTP)
- Content cache: mirrors content from Satellite to reduce WAN bandwidth
- Remote execution proxy: executes SSH/Ansible jobs on behalf of Satellite
- Puppet CA proxy: handles certificate signing for Puppet agents
- Realm/IdM proxy: integrates with FreeIPA for host enrollment
- Load balancing: distributes content and execution across multiple proxies

## Strengths
- Smart Proxy architecture is *the most architecturally sound part of Satellite* — offloading DHCP/DNS/TFTP to network-edge proxies is the right design
- Content caching is genuinely useful for multi-datacenter deployments
- Proxy isolation: a misconfigured DHCP proxy in DC1 does not affect DC2
- Plugin architecture: proxies can run different plugins per location
- Smart Proxy can run standalone (without Satellite) for Foreman deployments
- Both pull (content) and push (remote execution) models supported

## Weaknesses
- **Smart Proxy registration with Satellite is fragile**: cert-based auth fails silently; re-registration requires regenerating certificates
- **Content cache is a mirror, not a true CDN**: all content must pass through Satellite first; cache invalidation is manual
- **Proxy health is not monitored**: Satellite does not alert when a Smart Proxy goes offline; you discover it when hosts fail to provision
- **Feature asymmetry**: not all plugins are available on all platforms; features differ between RPM and containerized deployments
- **Smart Proxy cannot operate independently**: if Satellite is down, proxies cannot provision hosts, sign certs, or even serve cached content in some cases
- **Multiple proxies require manual synchronization**: no auto-discovery; must register each proxy by hand
- **Logging is inconsistent**: each plugin logs differently; troubleshooting a failed proxy requires checking 3 different log files
- **Smart Proxy version must match Satellite version**: `satellite-installer --upgrade` upgrades all proxies; you cannot run a proxy version behind
- **Containerized Smart Proxy (Capsule) is less capable**: the container version lacks some plugins (DHCP, DNS)

## Necessity
**Necessary** — The Smart Proxy pattern (edge proxies for network-local services) is the right architectural choice in Satellite and one of the few components that should be replicated in a replacement. The concept is correct; the implementation (cert management, version lock, fragile registration) needs improvement.

## Verdict
> "Smart Proxy is the one thing Red Hat got architecturally right. Too bad they wrapped it in Satellite's certificate hell."
>
> — Reddit /r/devops

Smart Proxy is a genuinely good piece of architecture that is let down by the surrounding Satellite ecosystem. The edge-proxy model for DHCP/DNS/TFTP/content distribution is exactly correct for multi-datacenter deployments. The pain points are all in the implementation details: certificate registration, version lock, opaque logging, lack of health monitoring. If building a replacement: keep the Smart Proxy concept, but use mutual TLS via short-lived certs with automatic renewal (like SPIFFE), Pluggable backend providers (ISC DHCP → Kea, BIND → CoreDNS, TFTP → HTTP), and independent proxy operation (proxy can serve cached content even if the central server is down).
