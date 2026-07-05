# Stage 11: Multi-Location

## Objective
Add location scoping (datacenters, AZs, regions) as a first-class dimension. Resources can be assigned to locations; hosts are routed to the nearest content source and logically grouped by location.

## Scope
- Location CRUD (create, list, show, update, delete)
- Location-tagged hosts: every host has a `location_id` set at registration or provisioning // provisioning as functionality is out of scope for this entire project
- Location-scoped content sources: which proxies serve which locations
- Location-scoped views: `tpm host list --location dc-east` shows only hosts in that location
- Location-aware content routing: server returns the nearest proxy URL for a host's content requests
- Location as a host group criterion: dynamic groups can filter by location

## Out of Scope
- Cross-location content view promotion (promotion is a global or per-location concept — TBD)
- Multi-org tenancy (explicitly eliminated)
- Geo-replication of the state database (single primary for v1)

## Key Decisions
- Locations are a flat list (region/datacenter/AZ), not hierarchical
- Every host has exactly one location (set at registration, changeable)
- Content distribution is location-aware: the server knows which proxies serve which locations
- Locations are NOT an ownership boundary — they are a placement label with routing semantics
- Location scoping for queries is a WHERE clause, not a separate schema or partition
- Proxies are assigned to locations; a proxy can serve multiple locations

## Acceptance Criteria
- Register a host with `--location dc-east` → host appears in `dc-east` queries only
- `tpm host list --location dc-west` returns hosts in DC West exclusively
- Host in `dc-east` requesting repo metadata → server returns `proxy-east.example.com` as the content source
- Move a host from `dc-east` to `dc-west` → content routing switches to the west proxy
- Dynamic group `west-prod` with filter `location = dc-west && label = prod` returns correct members
