# Hammer CLI

## Core Functionality
- Command-line interface for Satellite API operations
- Plugin architecture for per-component subcommands (hammer katello, hammer foreman, hammer subscription, etc.)
- CSV export for inventory, subscriptions, reports
- Scripting/automation interface for tasks that lack UI support or are too repetitive for the web interface

## Strengths
- Complete API coverage: everything the UI can do, Hammer can (in theory) do
- CSV export/import is useful for bulk operations (host registration, subscription attach)
- SSH execution mode for remote Hammer commands
- API key auth avoids interactive login for scripts
- Hammer plugins provide logical separation of subcommand domains

## Weaknesses
- **Excruciatingly slow**: Hammer subcommands take 2–30 seconds to complete; this is not network latency — it's client-side parser/initialization overhead
- **Inconsistent interface**: `hammer host list --organization "My Org"` vs `hammer subscription list --organization-id 1` vs `hammer content-view create --organization-label "my-org"` — three subcommands, three different ways to specify the org
- **Output formatting is broken**: `--output yaml` truncates fields; `--output json` is not valid JSON in some subcommands; colored output cannot be piped cleanly
- **Error messages are useless**: "Error: something went wrong" with no correlation ID, no suggestion, no HTTP status
- **Subcommand discovery is painful**: `hammer --help` prints 50+ subcommands; `hammer host --help` prints 40+ more; finding the right incantation requires Google
- **Argument validation fails late**: Hammer parses flags, makes an API call, and *then* validates; invalid arguments produce API errors, not CLI errors
- **No completion for dynamic values**: `hammer host list --search "name ~ "` cannot tab-complete hostnames; must know the query syntax
- **Version mismatches**: Hammer and Satellite versions must match; `hammer --version` produces a vague error if versions drift
- **No idempotent operations**: every Hammer command is create-or-fail; there is no `create-or-update`, no `apply`

## Necessity
**Necessary** — A CLI is essential for automation, scripting, and CI/CD integration. The web UI is too slow for regular operations. The concept of a Satellite CLI is non-negotiable.

## Verdict
> "I have a love-hate relationship with Hammer. Mostly hate. The love is Stockholm syndrome."
>
> — Spiceworks thread

Hammer is a textbook example of "wrapping a bad API with a bad CLI makes things worse, not better." The CLI should be the fastest, most reliable way to interact with Satellite — instead it's often slower and more frustrating than the UI. The inconsistency in flag naming and subcommand structure between plugins suggests each plugin was written by a different team with no shared conventions. The output formatting bugs are inexcusable in a tool whose primary job is machine-readable output for scripts. If redesigned from scratch: sub-100ms startup time, consistent flag conventions across all subcommands, proper JSON/YAML output that actually validates, completion for dynamic values, and a `tpm apply` mode for declarative state management.
