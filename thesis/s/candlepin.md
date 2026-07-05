# Candlepin

## Core Functionality
- Subscription entitlement management
- Pool management: import manifests, attach subscriptions to hosts, manage quantity/consumption
- Compliance checking: which hosts have which subscriptions, which are over/under-allocated
- Owner (org) management for multi-tenant subscription isolation
- Rules engine for subscription entitlement (product + quantity + date logic)

## Strengths
- Subscription pool model is comprehensive — handles stacking, quantity, multi-year, and virtual guest entitlements
- Compliance calculation is mathematically correct (when it works)
- Multi-org support for subscription isolation works better than other parts of Satellite
- Manifest-based subscription import from the Red Hat Customer Portal is a clean air-gap mechanism
- Rules engine (JRuby-based) allows custom entitlement logic without recompiling

## Weaknesses
- **Java (Tomcat) stack is operationally heavy**: Candlepin runs in Tomcat, consuming 2–4 GB RAM minimum; requires Java tuning expertise most sysadmins don't have
- **Memory footprint is disproportionate**: a subscription entitlement engine should not be the most memory-hungry component in the stack
- **Manifest management is manual**: manifests expire; regenerating and re-importing is a manual workflow; no auto-renewal
- **Rules engine is opaque**: JRuby rules are hard to debug; stack traces are indecipherable; custom rules break on upgrade
- **Virtual guest mapping is unreliable**: hypervisor-to-guest mapping drifts; over-consumption detection fails silently
- **API performance degrades with scale**: pool listing for orgs with 10k+ entitlements times out
- **Entitlement removal is a cascade**: removing one subscription can ripple and break unrelated hosts; recovery requires re-attaching everything
- **No dry-run mode**: cannot ask "what happens if I remove this subscription" without actually doing it

## Necessity
**Partially necessary** — Subscription management is a requirement for RHEL compliance, but an external entitlement engine is not inherently needed. The subscription model itself is a Red Hat business construct (per-socket, per-guest, per-node entitlements) that exists primarily for licensing compliance rather than technical necessity. If Satellite were subscription-agnostic, Candlepin would not exist.

## Verdict
> "Candlepin is the least bad part of Satellite, which tells you how low the bar is."
>
> — Hacker News thread

Candlepin is a Java behemoth solving a problem that only exists because of Red Hat's perverse subscription model. The entitlement logic is genuinely complex (virtualization entitlements, multi-socket counting, guest-to-host mapping), but running Tomcat + Java for what is essentially a CRUD app with a rule engine is architectural overkill. The service itself is more reliable than Pulp or Katello, but that's damning with faint praise. In a world without per-socket RHEL licensing, Candlepin evaporates. If the goal is a subscription-agnostic platform, Candlepin should be replaced with a lightweight metering service (a few thousand lines of Go/Rust, SQLite-backed, no JVM).
