# Puppet (in Satellite)

## Core Functionality
- Configuration management integration: Satellite acts as a Puppet master/server
- Environment-based Puppet environments mapped to Satellite lifecycle environments
- ENC (External Node Classifier): Satellite provides host parameters and classes to Puppet via API
- Report collection: Puppet run reports are stored in Satellite's database
- Module management: import Puppet classes from modules into Satellite data structures

## Strengths
- Environment mapping is conceptually elegant: dev → dev Puppet env, prod → prod Puppet env
- ENC integration means host parameters defined in Satellite are available as Puppet facts/variables
- Report storage keeps Puppet run history alongside Satellite data
- One less Puppet master to manage — Satellite hosts Puppet server
- Encrypted reports over HTTPS

## Weaknesses
- **Satellite 6.x ships an EOL version of Puppet**: Puppet 6 (and earlier) is end-of-life; users are stuck on unsupported software
- **Puppet server embedded in Satellite is hard to customize**: adding modules, configuring environments, tuning JVM — all requires fighting with satellite-installer
- **Performance is abysmal**: Puppet runs on managed hosts block while Satellite's Puppet server compiles catalogs; at 500+ hosts, catalog compilation takes minutes
- **RBAC doesn't integrate**: Puppet's own RBAC is separate from Satellite's; have to manage two permission systems
- **Module management is manual**: import Puppet classes, update environments, assign host groups — all manual steps; no Git-based workflow
- **Satellite 6.x Puppet is effectively deprecated**: Red Hat has signaled Ansible as the future; Puppet integration receives minimal bugfixes
- **Upgrade hell**: Puppet version bumps in Satellite require full content view republishing and host re-registration
- **ENC API is fragile**: Satellite's ENC endpoint can be slow or unresponsive, causing Puppet agent timeouts on every host run

## Necessity
**Unnecessary (in 2024+)** — Puppet integration was important when Satellite 6 launched (2014). In 2024+, Red Hat has declared Ansible the primary configuration management tool. Puppet is a legacy integration that adds complexity, performance overhead, and security surface for diminishing returns. Most Satellite shops have migrated or are migrating to Ansible-based config management.

## Verdict
> "Satellite killed Puppet for me. I used to love Puppet. Now I associate it with 3-hour content view publishes."
>
> — Blog post: "Why I Left Satellite"

Puppet in Satellite is legacy software that Red Hat has already mentally abandoned. The integration was never great — it was bolted on, slow, and hard to troubleshoot. The environment-mapping idea was clever but the execution was buried under Rails overhead and JDK memory allocation for Puppet Server. If you are building a replacement, do not embed a configuration management engine. Integrate with Ansible, Salt, or Nix via a pluggable execution layer. Let CM tools be CM tools; do not become one.
