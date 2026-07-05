# Apache httpd (in Satellite)

## Core Functionality
- Reverse proxy for all Satellite web services: Foreman (Rails), Candlepin (Tomcat), Pulp content app, Katello API
- SSL/TLS termination for all Satellite HTTPS traffic
- Virtual hosting for multiple Satellite services on port 443
- Content distribution: serves RPM/deb repos to managed hosts
- Authentication passthrough (Kerberos, LDAP, SSO)

## Strengths
- Apache is battle-tested; it handles HTTP at scale
- Reverse proxy configuration is flexible (mod_proxy, mod_rewrite, mod_ssl)
- SSL termination with mod_ssl is configurable and well-documented
- mod_auth_kerb / mod_authnz_ldap integration for enterprise SSO
- Content delivery via plain HTTP is fast (no auth overhead for repo access)
- Handles large file transfers (ISO/RPM) well with correct tuning

## Weaknesses
- **Configuration is auto-generated and opaque**: `satellite-installer` rewrites httpd config; custom changes are lost on every upgrade; the config is hundreds of lines with no comments explaining why
- **Inter-service routing is fragile**: ProxyPass rules mapping `/pulp`, `/rhsm`, `/katello`, `/foreman` must be in the exact right order; a misordering causes silent routing failures
- **Memory consumption is high**: Apache MPM prefork spawns many processes; each serves one connection; memory adds up
- **No modern HTTP/2 or HTTP/3 by default**: Satellite ships with HTTP/1.1; multiplexed transfers would speed up content sync and distribution significantly
- **TLS certificate management is manual**: custom certs require hammer commands and service restarts; cert rotation is error-prone
- **mod_security is not configured**: ships with no WAF rules despite being internet-facing in many deployments
- **Health checking is absent**: httpd has no built-in health endpoint; you rely on port checks that don't verify routing is functional
- **Log rotation is not configured**: httpd logs in `/var/log/httpd/` grow unbounded; auto-rotation must be manually set up

## Necessity
**Necessary (but replaceable)** — A reverse proxy is essential for routing HTTPS traffic to multiple backend services. Apache is one option; it works but adds memory overhead. Lighter alternatives (Caddy, HAProxy, Nginx, Traefik) would be more appropriate for a modern stack.

## Verdict
> "Satellite uses Apache like a hammer drives screws. Wrong tool, but it's the only tool in the box."
>
> — Stack Overflow answer

Apache httpd in Satellite works but is heavier than needed. The auto-generated configs, fragility of ProxyPass ordering, and lack of HTTP/2 are the main pain points. If building from scratch, use Caddy (automatic TLS, HTTP/2/3, smaller footprint) or embed TLS directly in the server binary (as Go/Rust servers commonly do). Eliminating Apache removes an entire class of configuration drift and cert renewal problems.
