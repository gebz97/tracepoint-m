# Satellite REST API

## Core Functionality
- RESTful HTTP API for all Satellite operations (Foreman, Katello, Candlepin, Pulp)
- JSON request/response for all endpoints
- API key authentication (HTTP Basic, OAuth)
- Pagination, search, and sorting via query parameters
- Versioned endpoints (`/api/v2/`)
- Swagger/OpenAPI documentation (Katello plugin)
- CRUD for hosts, content views, repositories, subscriptions, activation keys, etc.

## Strengths
- Comprehensive: virtually every UI action has an API equivalent
- Versioned paths allow controlled migration
- JSON responses are well-structured (when they return)
- API key auth enables headless automation
- OpenAPI spec exists (mostly complete) — enables client generation
- Hammer CLI uses the same API, so anything scriptable is API-accessible

## Weaknesses
- **Response times are terrible**: API requests take 500ms–30s for operations that should be sub-100ms (listing hosts, searching content views)
- **Pagination is broken at scale**: the `per_page` parameter has a default of 20; requesting page 100 of 10k hosts takes exponentially longer than page 1
- **Search API is inconsistent across endpoints**: `hosts` uses `search=name~foo`, `content_views` uses `name=foo`, `subscriptions` uses `?search=foo` — three different syntaxes
- **Error responses are useless**: `{ "error": { "message": "Internal Server Error" } }` with no `request_id`, no correlation ID, no details
- **Rate limiting is global**: one org spamming the API triggers rate limits for *all* orgs
- **No bulk endpoints**: updating 1,000 hosts requires 1,000 sequential PATCH requests; no batch or async bulk API
- **Hypermedia is missing**: no HAL/JSON:API links; clients must construct URLs manually
- **Candlepin API is separate**: Candlepin runs on port 8443 with its own auth, its own error format, and its own pagination — it feels like a different product
- **Pulp API is also separate**: Pulp v3 has its own API on `/v3/` with its own auth and task model
- **API documentation drifts from reality**: OpenAPI specs describe endpoints that 404 in production; parameters documented as optional are actually required
- **No event stream / webhooks**: no way to subscribe to host registration, errata import, or content view events — must poll constantly

## Necessity
**Necessary** — An API is table stakes for any modern infrastructure platform. The concept is correct; the execution is fragmented and poorly performing.

## Verdict
> "The Satellite API is comprehensive in the same way Wikipedia is comprehensive — it contains everything, but finding what you need is an ordeal."
>
> — DevOps forum discussion

The API suffers from the "multiple teams, no shared standards" problem that plagues all of Satellite. Three separate APIs (Foreman/Katello, Candlepin, Pulp) with different auth, different error formats, different pagination, and different search syntax. For a replacement: single unified API gateway (gRPC + REST bridge), consistent error format with correlation IDs, sub-100ms P50 response times, real pagination (cursor-based), built-in bulk operations, webhook event stream, and client libraries generated from the proto definitions.
