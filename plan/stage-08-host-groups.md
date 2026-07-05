# Stage 8: Host Groups

## Objective
Design and implement a simple, flat host grouping system for bulk operations. No parameter inheritance, no hierarchy complexity — groups are just named sets of hosts.

## Scope
- Group CRUD (create, list, show, delete)
- Static membership: explicitly add/remove hosts
- Dynamic membership: label-based or fact-based queries evaluated on membership check (not stored membership)
- Group membership query: `tpm group show --hosts <name>` lists all hosts in a group
- Bulk action targeting: errata apply, package install/update, script execution via group reference
- Group nesting or flat? (to be decided during implementation)

## Out of Scope
- Parameter inheritance (eliminated)
- Host group → content view binding (activation keys handle that)
- Configuration management integration (deferred to future discussion)

## Key Decisions
- No nesting or inheritence, flat tag-style labelling
- No dynamic groups
- Static groups store explicit host_id → group_id mappings (junction table)
- A host can belong to N groups
- Groups have no configuration payload — they are purely organizational
- PostgreSQL: static groups use a `group_members` junction table with index on `(group_id, host_id)`

## Acceptance Criteria
- Create static group `web-servers`, add 3 hosts → group shows 3 members
- `tpm host list --group web-servers` returns the 3 member hosts
- Deleting a group removes membership records but does not affect hosts
- Bulk errata apply targeting `web-servers` group works (depends on remote execution integration)
