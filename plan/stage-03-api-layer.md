# Stage 3: API Layer

## Objective
Design and build the API surface. All operations exposed over REST/HTTP. Tight PostgreSQL integration — every endpoint maps to a well-tuned query.

## Scope
- REST API design: resource-oriented endpoints, standard HTTP methods
- JSON request/response bodies
- Consistent pagination model across all list endpoints
- Single search/filter query language across all resources
- API key authentication
- Health check and readiness endpoints
- API documentation (OpenAPI or equivalent)

## Out of Scope
- gRPC (not happening)
- Rate limiting per API key
- request_id or structured error envelopes
- Webhooks/event stream (deferred to workflow engine stage)
- Client registration API surface (Stage 5 adds those endpoints)

## Key Decisions
- REST/HTTP only — no gRPC
- Basic auth (username + password) and API keys as auth mechanisms for v1
- Pagination model: TBD (offset-based, cursor-based, or page-based — needs evaluation against PostgreSQL query patterns)
- Search/filter: TBD (need to evaluate a syntax that maps cleanly to PostgreSQL WHERE clauses without a complex query language)
- Error responses: whatever makes sense for the consumer — don't overengineer
- OpenAPI spec written by hand or generated from code annotations — no proto dependency
- No rate limiting — ever. The server should be fast enough. If it's not, fix the queries, not the client.

## Acceptance Criteria
- `tpm host list` returns hosts with working pagination
- `tpm host list --search "name ~ web"` returns filtered results
- API key auth works: valid key → access, missing key → 401
- `GET /health` returns 200, `GET /ready` returns 200 when DB is reachable
- OpenAPI spec covers all v1 endpoints and renders correctly
