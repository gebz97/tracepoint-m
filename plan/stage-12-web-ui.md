# Stage 12: Web UI (Vue 3 + TypeScript)

## Objective
Build a fast, responsive single-page application for all Tracepoint operations. The UI is a thin client over the REST API — no server-side rendering, no embedded business logic. Every UI action has an API equivalent.

## Stack
- Vue 3 + Composition API
- TypeScript (strict mode)
- Vite (build tooling)
- Pinia (state management)
- Vue Router (client-side routing)
- TanStack Table (data tables)
- Tailwind CSS (utility-first styling, no component library — avoid bloated abstractions)

## Design Principles
- **Thin client**: every page loads data from the REST API. No backend-embedded logic. If the API can't do it, the UI can't do it.
- **Sub-second page loads**: lazy-load routes, prefetch on hover, cache aggressively. Satellite's 5–30s page loads are the explicit antipattern.
- **Search-first**: every list view has a persistent search/filter bar. One search syntax, consistent across all resources.
- **Keyboard-driven**: `j`/`k` navigation, `/` to focus search, `Esc` to dismiss. Power users should never need the mouse.
- **Minimal dependencies**: Vue + TanStack Table + Tailwind. No Material UI, no Vuetify, no PrimeVue. Compose from primitives.

## Page Structure

### 1. Dashboard (`/`)
- Host count by status (active, unreachable, stale)
- Errata summary: critical/high/medium/low with host counts
- Recent task activity (last 10 workflow tasks)
- Content sync status (last sync per repo, staleness indicator)
- Smart proxy health grid

### 2. Hosts (`/hosts`)
- Paginated list with inline search: `name ~ web`, `os = rhel8`, `location = dc-east`, `group = production`
- Columns: name, OS, IP, location, last check-in, errata count, status
- Bulk selection → bulk actions (errata apply, package install, group add)
- Host detail page (`/hosts/:id`): facts, installed packages, applicable errata, content view/env, group memberships, activity log

### 3. Content (`/content`)
- **Repos** (`/content/repos`): list repos, sync status, package count, last sync time. Repo detail with package list.
- **Packages** (`/content/packages`): searchable package list, NEVRA, arch, repo membership, size. Dedup stats (unique vs total).
- **Content Views** (`/content/views`): list, create, publish, promote. Content view detail: filter rules, package list, version history.
- **Lifecycle Environments** (`/content/environments`): visual DAG of environment chain. Drag-to-reorder. Promotion actions inline.

### 4. Errata (`/errata`)
- Errata list with severity filter (critical/high/medium/low)
- Columns: errata ID (e.g. RHSA-2024:0001), severity, title, affected hosts count, publish date
- Errata detail: description, CVE list, affected packages, affected hosts
- "Apply to host" action (triggers workflow task)
- Errata source status (last import per OVAL/USN/NVD feed)

### 5. Activation Keys (`/keys`)
- Key list with usage stats (last used, use count, host count)
- Key detail: bound content view, environment, repo sets per distro family, expiry, revoked status
- Create/edit form: distro-specific repo configuration (tabbed: RHEL, Debian, SUSE)

### 6. Host Groups (`/groups`)
- Group list with member count
- Group detail: member list, add/remove hosts
- Create/edit form: name, description, static member list

### 7. Locations (`/locations`)
- Location list with host count and proxy assignment
- Location detail: hosts, assigned proxies, content routing
- Create/edit form: name, description, proxy assignments

### 8. Smart Proxies (`/proxies`)
- Proxy grid: name, location, status (online/offline), cache hit ratio, disk usage, CPU/memory
- Proxy detail: health metrics, cached content list, connection history
- Alerts: proxy unreachable for >N minutes

### 9. Tasks (`/tasks`)
- Task list: name, status (queued/running/completed/failed/cancelled), duration, enqueued_at
- Task detail: step-by-step progress, DAG visualization (fan-out), logs, OpenTelemetry spans
- Cancel button for running tasks
- Retry button for failed tasks

### 10. Settings (`/settings`)
- API key management (create, list, revoke)
- Global config: fact refresh interval, host stale threshold, SSH connection pool size
- Audit log: key usage, host registrations, content promotions

## Route Plan

```
/                                          → Dashboard
/hosts                                     → Host list
/hosts/:id                                 → Host detail
/content/repos                             → Repo list
/content/repos/:id                         → Repo detail
/content/packages                          → Package list
/content/views                             → Content view list
/content/views/:id                         → Content view detail
/content/environments                      → Environment DAG
/errata                                    → Errata list
/errata/:id                                → Errata detail
/keys                                      → Activation key list
/keys/:id                                  → Activation key detail
/groups                                    → Group list
/groups/:id                                → Group detail
/locations                                 → Location list
/locations/:id                             → Location detail
/proxies                                   → Smart proxy list
/proxies/:id                               → Smart proxy detail
/tasks                                     → Task list
/tasks/:id                                 → Task detail
/settings                                  → Settings
/settings/keys                             → API key management
/settings/audit                            → Audit log
```

## Data Fetching Pattern
- One composable per resource: `useHosts()`, `useRepos()`, `useErrata()`, etc.
- TanStack Query for caching, deduplication, background refetch, optimistic updates
- Search/filter params synced to URL query strings (shareable links, browser back/forward)
- Pagination: offset-based, synced to URL (`?page=2&per_page=50`)

## Component Structure
```
src/
├── app.ts                         # Vue app entry
├── router.ts                      # Route definitions
├── stores/                        # Pinia stores (if needed beyond TanStack Query)
├── composables/
│   ├── useHosts.ts
│   ├── useRepos.ts
│   ├── usePackages.ts
│   ├── useContentViews.ts
│   ├── useEnvironments.ts
│   ├── useErrata.ts
│   ├── useKeys.ts
│   ├── useGroups.ts
│   ├── useLocations.ts
│   ├── useProxies.ts
│   └── useTasks.ts
├── components/
│   ├── layout/
│   │   ├── AppShell.vue           # Sidebar + top bar + main content
│   │   ├── Sidebar.vue
│   │   └── TopBar.vue
│   ├── hosts/
│   │   ├── HostTable.vue
│   │   ├── HostDetail.vue
│   │   └── HostFacts.vue
│   ├── content/
│   │   ├── RepoTable.vue
│   │   ├── PackageTable.vue
│   │   ├── ContentViewTable.vue
│   │   ├── ContentViewPublish.vue
│   │   ├── EnvironmentDAG.vue
│   │   └── FilterRuleEditor.vue
│   ├── errata/
│   │   ├── ErrataTable.vue
│   │   ├── ErrataDetail.vue
│   │   └── SeverityBadge.vue
│   ├── keys/
│   │   ├── KeyTable.vue
│   │   ├── KeyEditor.vue
│   │   └── DistroRepoConfig.vue
│   ├── groups/
│   │   ├── GroupTable.vue
│   │   └── GroupMemberPicker.vue
│   ├── locations/
│   │   ├── LocationTable.vue
│   │   └── LocationProxyAssign.vue
│   ├── proxies/
│   │   ├── ProxyGrid.vue
│   │   └── ProxyHealth.vue
│   ├── tasks/
│   │   ├── TaskTable.vue
│   │   ├── TaskDetail.vue
│   │   └── TaskDAG.vue
│   └── shared/
│       ├── DataTable.vue          # Generic wrapper around TanStack Table
│       ├── SearchBar.vue
│       ├── Pagination.vue
│       ├── StatusBadge.vue
│       ├── ConfirmDialog.vue
│       └── EmptyState.vue
├── pages/                         # Route-level components
│   ├── Dashboard.vue
│   ├── Hosts.vue
│   ├── HostDetail.vue
│   ├── Repos.vue
│   ├── RepoDetail.vue
│   ├── Packages.vue
│   ├── ContentViews.vue
│   ├── ContentViewDetail.vue
│   ├── Environments.vue
│   ├── Errata.vue
│   ├── ErrataDetail.vue
│   ├── Keys.vue
│   ├── KeyDetail.vue
│   ├── Groups.vue
│   ├── GroupDetail.vue
│   ├── Locations.vue
│   ├── LocationDetail.vue
│   ├── Proxies.vue
│   ├── ProxyDetail.vue
│   ├── Tasks.vue
│   ├── TaskDetail.vue
│   └── Settings.vue
└── api/
    ├── client.ts                  # Axios/fetch wrapper, base URL, auth headers
    ├── types.ts                   # TypeScript interfaces matching API responses
    └── endpoints.ts               # Typed API functions per resource
```

## Build & Dev
- `pnpm dev` — Vite dev server with HMR
- `pnpm build` — production build, output to `dist/`
- `pnpm typecheck` — `vue-tsc --noEmit`
- `pnpm lint` — ESLint + @typescript-eslint
- `pnpm test` — Vitest for unit tests, Playwright for E2E (deferred)

## Acceptance Criteria
- Dashboard loads in <1s with 10k hosts
- Host list with search/filter/pagination works and URL reflects current state
- Content view publish and promote actions trigger workflow tasks and show progress
- Errata list loads and filters by severity in <500ms
- Activation key create/edit supports multi-distro repo configuration
- Smart proxy health grid updates in real-time (polling or SSE)
- Keyboard navigation works on all list views
- `pnpm build` produces a bundle <200KB gzipped
- All TypeScript compiles with strict mode, zero `any` types
