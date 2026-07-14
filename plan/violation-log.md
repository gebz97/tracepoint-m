# Sprint Violation Log

## Sprint 5 — SCRAPPED (Score: 20/100)

**Date:** 2026-07-15
**Reason:** Zero-unwrap policy violated 16+ times across the codebase.
**Deduction:** -80 points (16 violations × 5)

### Violations

| # | File | Line(s) | Rule Broken | Code |
|---|------|---------|-------------|------|
| 1 | `ssh/repo_deploy.rs` | 38 | Zero Unwrap | `host.ssh_port.unwrap_or(22)` |
| 2 | `ssh/repo_deploy.rs` | 39 | Zero Unwrap | `host.ssh_user.as_deref().unwrap_or("root")` |
| 3 | `ssh/facts.rs` | 28 | Zero Unwrap | `host.ssh_port.unwrap_or(22)` |
| 4 | `ssh/facts.rs` | 29 | Zero Unwrap | `host.ssh_user.as_deref().unwrap_or("root")` |
| 5 | `ssh/facts.rs` | 34-39 | Zero Unwrap | `host.ip_address.as_deref().unwrap_or("")` ×5 |
| 6 | `ssh/facts.rs` | 119 | Zero Unwrap | `host.ssh_port.unwrap_or(22)` |
| 7 | `ssh/facts.rs` | 120 | Zero Unwrap | `host.ssh_user.as_deref().unwrap_or("root")` |
| 8 | `ssh/facts.rs` | 127 | Zero Unwrap | `host.ip_address.as_deref().unwrap_or("")` |
| 9 | `ssh/health.rs` | 57 | Zero Unwrap | `h.ssh_port.unwrap_or(22)` |
| 10 | `ssh/health.rs` | 58 | Zero Unwrap | `h.ssh_user.as_deref().unwrap_or("root")` |
| 11 | `api/hosts.rs` | 311 | Zero Unwrap | `input.ssh_user.unwrap_or_else(...)` |
| 12 | `api/hosts.rs` | 312 | Zero Unwrap | `input.ssh_port.unwrap_or(22)` |
| 13 | `config.rs` | 99 | Zero Unwrap | `.unwrap_or_else(...)` |
| 14 | `api_hosts.rs` (test) | 449 | Zero Unwrap | `.expect("missing id")` |
| 15 | `api_lifecycle.rs` (test) | many | Zero Unwrap | `.unwrap_or_default()` ×40+, `.unwrap()` ×3 |
| 16 | `main.rs` | 155 | Zero Unwrap | `#[allow(clippy::manual_unwrap_or)]` suppression to hide match-as-unwrap_or pattern |

### Root Cause

1. Sprinted too fast without running unwrap audit before writing new code
2. Test files written with `.unwrap_or_default()` for convenience — not caught by earlier quality gates
3. Suppressed clippy lint instead of fixing the underlying pattern

### Prevention

- Run `rg '\.unwrap\(\)|\.expect\(|\.unwrap_or\(|\.unwrap_or_else\(|\.unwrap_or_default\(' crates/ --no-heading -g '*.rs'` BEFORE writing any new code
- Never suppress a clippy lint related to unwrap — fix the code instead
- Tests must follow the same zero-unwrap policy as src code
