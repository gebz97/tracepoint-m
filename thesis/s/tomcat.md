# Tomcat (Apache Tomcat)

## Core Functionality
- Java application server for Candlepin
- Serves the Candlepin REST API on a dedicated port (8443)
- Manages Candlepin's JDBC connections to PostgreSQL
- Handles worker thread pool for subscription API requests

## Strengths
- Tomcat is a mature, stable Java servlet container
- Thread pool isolation prevents Candlepin from starving other services
- Tomcat's connector architecture is well-understood and tunable
- Deploying a WAR is a standard Java pattern; predictable lifecycle
- JMX monitoring exposes JVM internals for advanced debugging

## Weaknesses
- **JVM overhead is monumental for what Candlepin does**: Candlepin is a CRUD REST API with a Ruby rules engine; it does not need a 2 GB JVM heap
- **GC pauses affect API latency**: under load, JVM garbage collection pauses Candlepin API responses; subscription lookups that should take 50ms take 2 seconds
- **Tomcat-specific tuning is required**: `catalina.sh`, `setenv.sh`, `server.xml` — every Satellite admin must learn Java/Tomcat tuning to keep Candlepin stable; most are not Java sysadmins
- **TLS configuration duplication**: Tomcat has its own SSL connector config separate from Apache httpd; cert renewal must update both
- **No graceful shutdown**: Tomcat shutdown can orphan database connections; PostgreSQL accumulates dead connections
- **Classloader issues on upgrade**: Candlepin WAR upgrades can cause classloader conflicts; multiple `.jar` versions in the classpath cause `NoSuchMethodError` at runtime
- **Memory footprint grows with subscription count**: more subscriptions = more Hibernate objects in heap = more GC pressure; unbounded growth with no built-in eviction

## Necessity
**Unnecessary** — Candlepin's subscription management functionality could be implemented in a compiled language with a fraction of the memory and CPU overhead. Tomcat exists because Candlepin was written in Java (for enterprise buy-in reasons). A 5k-line Rust or Go service would replace Tomcat + Candlepin with better performance, lower memory, and no GC pauses.

## Verdict
> "Someone at Red Hat really loved Java in 2011, and we've all been paying for it ever since."
>
> — Reddit /r/sysadmin

Tomcat is the clearest example of architectural overkill in Satellite. A Java application server + JVM heap + WAR deployment + Hibernate ORM for a REST API that manages subscription entitlements. The Java ecosystem choice was made for Red Hat's internal organizational reasons (JBoss/Java heritage), not for sysadmin benefit. Every megabyte of Tomcat's memory footprint, every GC pause, every classloader conflict is a tax sysadmins pay for Red Hat's technology stack decisions. In a replacement project: no JVM, no Tomcat, no Java.
