-- Tracepoint core schema

-- Hosts
CREATE TABLE hosts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL,
    ip_address VARCHAR(45),
    os_family VARCHAR(50) NOT NULL,
    os_version VARCHAR(50),
    architecture VARCHAR(50),
    kernel_version VARCHAR(100),
    status VARCHAR(20) NOT NULL DEFAULT 'active',
    location_id UUID,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_hosts_name ON hosts (name);
CREATE INDEX idx_hosts_status ON hosts (status);
CREATE INDEX idx_hosts_location_id ON hosts (location_id);
CREATE INDEX idx_hosts_os_family ON hosts (os_family);

-- Host facts (key-value store per host)
CREATE TABLE host_facts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    host_id UUID NOT NULL REFERENCES hosts(id) ON DELETE CASCADE,
    fact_key VARCHAR(255) NOT NULL,
    fact_value TEXT NOT NULL,
    collected_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (host_id, fact_key)
);

CREATE INDEX idx_host_facts_host_id ON host_facts (host_id);

-- Installed packages per host (populated by SSH fact collection)
CREATE TABLE host_installed_packages (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    host_id UUID NOT NULL REFERENCES hosts(id) ON DELETE CASCADE,
    name VARCHAR(255) NOT NULL,
    version VARCHAR(100) NOT NULL,
    release VARCHAR(100),
    epoch VARCHAR(20),
    arch VARCHAR(50),
    pkg_type VARCHAR(10) NOT NULL DEFAULT 'rpm',
    UNIQUE (host_id, name, version, release, epoch, arch, pkg_type)
);

CREATE INDEX idx_host_installed_packages_host_id ON host_installed_packages (host_id);
CREATE INDEX idx_host_installed_packages_name ON host_installed_packages (name);

-- Repositories
CREATE TABLE repos (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL UNIQUE,
    url TEXT NOT NULL,
    repo_type VARCHAR(10) NOT NULL DEFAULT 'rpm',
    sync_status VARCHAR(20) NOT NULL DEFAULT 'pending',
    last_synced_at TIMESTAMPTZ,
    package_count INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_repos_name ON repos (name);
CREATE INDEX idx_repos_repo_type ON repos (repo_type);

-- Packages (content-addressable)
CREATE TABLE packages (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL,
    version VARCHAR(100) NOT NULL,
    release VARCHAR(100),
    epoch VARCHAR(20),
    arch VARCHAR(50),
    pkg_type VARCHAR(10) NOT NULL DEFAULT 'rpm',
    size_bytes BIGINT NOT NULL DEFAULT 0,
    content_hash VARCHAR(128) NOT NULL,
    summary TEXT,
    description TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (name, version, release, epoch, arch, pkg_type)
);

CREATE INDEX idx_packages_name ON packages (name);
CREATE INDEX idx_packages_content_hash ON packages (content_hash);
CREATE INDEX idx_packages_pkg_type ON packages (pkg_type);

-- Repo ↔ Package mapping
CREATE TABLE repo_packages (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    repo_id UUID NOT NULL REFERENCES repos(id) ON DELETE CASCADE,
    package_id UUID NOT NULL REFERENCES packages(id) ON DELETE CASCADE,
    UNIQUE (repo_id, package_id)
);

CREATE INDEX idx_repo_packages_repo_id ON repo_packages (repo_id);
CREATE INDEX idx_repo_packages_package_id ON repo_packages (package_id);

-- Lifecycle environments (ordered DAG)
CREATE TABLE environments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL UNIQUE,
    description TEXT,
    priority INTEGER NOT NULL DEFAULT 0,
    content_view_id UUID,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_environments_name ON environments (name);
CREATE INDEX idx_environments_priority ON environments (priority);

-- Content views
CREATE TABLE content_views (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL UNIQUE,
    description TEXT,
    status VARCHAR(20) NOT NULL DEFAULT 'draft',
    filter_rules JSONB NOT NULL DEFAULT '[]',
    published_at TIMESTAMPTZ,
    version INTEGER NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_content_views_name ON content_views (name);
CREATE INDEX idx_content_views_status ON content_views (status);

-- Content view ↔ Package filtering snapshot
CREATE TABLE content_view_packages (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    content_view_id UUID NOT NULL REFERENCES content_views(id) ON DELETE CASCADE,
    package_id UUID NOT NULL REFERENCES packages(id) ON DELETE CASCADE,
    UNIQUE (content_view_id, package_id)
);

CREATE INDEX idx_content_view_packages_cv_id ON content_view_packages (content_view_id);

-- Environment ↔ Content view binding (the pointer swap for promotion)
CREATE TABLE environment_content_views (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    environment_id UUID NOT NULL REFERENCES environments(id) ON DELETE CASCADE,
    content_view_id UUID NOT NULL REFERENCES content_views(id) ON DELETE CASCADE,
    promoted_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (environment_id)
);

CREATE INDEX idx_env_cv_environment_id ON environment_content_views (environment_id);

-- Composite content views (union of multiple CVs)
CREATE TABLE composite_content_views (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL UNIQUE,
    description TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE composite_content_view_members (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    composite_id UUID NOT NULL REFERENCES composite_content_views(id) ON DELETE CASCADE,
    content_view_id UUID NOT NULL REFERENCES content_views(id) ON DELETE CASCADE,
    UNIQUE (composite_id, content_view_id)
);

-- Errata
CREATE TABLE errata (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    errata_id VARCHAR(100) NOT NULL UNIQUE,
    severity VARCHAR(20) NOT NULL DEFAULT 'unknown',
    title TEXT NOT NULL,
    description TEXT,
    issue_date TIMESTAMPTZ,
    source VARCHAR(50) NOT NULL,
    cve_ids TEXT[] NOT NULL DEFAULT '{}',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_errata_errata_id ON errata (errata_id);
CREATE INDEX idx_errata_severity ON errata (severity);
CREATE INDEX idx_errata_source ON errata (source);

-- Errata ↔ Package mapping
CREATE TABLE errata_packages (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    errata_id UUID NOT NULL REFERENCES errata(id) ON DELETE CASCADE,
    package_id UUID NOT NULL REFERENCES packages(id) ON DELETE CASCADE,
    fixed_version VARCHAR(100) NOT NULL,
    UNIQUE (errata_id, package_id)
);

CREATE INDEX idx_errata_packages_errata_id ON errata_packages (errata_id);

-- Activation keys
CREATE TABLE activation_keys (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    token VARCHAR(100) NOT NULL UNIQUE,
    name VARCHAR(255) NOT NULL,
    content_view_id UUID REFERENCES content_views(id),
    environment_id UUID REFERENCES environments(id),
    distro_map JSONB NOT NULL DEFAULT '{}',
    max_uses INTEGER,
    use_count INTEGER NOT NULL DEFAULT 0,
    expires_at TIMESTAMPTZ,
    revoked_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_activation_keys_token ON activation_keys (token);

-- Activation key usage log (append-only)
CREATE TABLE activation_key_usage (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    key_id UUID NOT NULL REFERENCES activation_keys(id) ON DELETE CASCADE,
    host_id UUID REFERENCES hosts(id),
    resolved_config JSONB NOT NULL DEFAULT '{}',
    used_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_ak_usage_key_id ON activation_key_usage (key_id);

-- Host groups
CREATE TABLE groups (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL UNIQUE,
    description TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_groups_name ON groups (name);

-- Group membership
CREATE TABLE group_members (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    group_id UUID NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
    host_id UUID NOT NULL REFERENCES hosts(id) ON DELETE CASCADE,
    UNIQUE (group_id, host_id)
);

CREATE INDEX idx_group_members_group_id ON group_members (group_id);
CREATE INDEX idx_group_members_host_id ON group_members (host_id);

-- Locations
CREATE TABLE locations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL UNIQUE,
    description TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_locations_name ON locations (name);

-- Location ↔ Proxy assignment
CREATE TABLE location_proxies (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    location_id UUID NOT NULL REFERENCES locations(id) ON DELETE CASCADE,
    proxy_id UUID NOT NULL,
    UNIQUE (location_id, proxy_id)
);

-- Tasks
CREATE TABLE tasks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'queued',
    priority INTEGER NOT NULL DEFAULT 0,
    parent_task_id UUID REFERENCES tasks(id),
    depends_on UUID[] NOT NULL DEFAULT '{}',
    payload JSONB NOT NULL DEFAULT '{}',
    result JSONB,
    timeout_ms BIGINT,
    max_retries INTEGER NOT NULL DEFAULT 0,
    retry_count INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    started_at TIMESTAMPTZ,
    completed_at TIMESTAMPTZ
);

CREATE INDEX idx_tasks_status ON tasks (status);
CREATE INDEX idx_tasks_priority ON tasks (priority);
CREATE INDEX idx_tasks_parent_task_id ON tasks (parent_task_id);

-- Task spans (OpenTelemetry)
CREATE TABLE task_spans (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    task_id UUID NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    step_name VARCHAR(255) NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'running',
    duration_ms BIGINT,
    error TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_task_spans_task_id ON task_spans (task_id);

-- API keys
CREATE TABLE api_keys (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL,
    key_hash VARCHAR(128) NOT NULL UNIQUE,
    key_prefix VARCHAR(10) NOT NULL,
    scopes TEXT[] NOT NULL DEFAULT '{}',
    expires_at TIMESTAMPTZ,
    revoked_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_api_keys_key_hash ON api_keys (key_hash);

-- Audit log (append-only)
CREATE TABLE audit_log (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    actor VARCHAR(255) NOT NULL,
    action VARCHAR(100) NOT NULL,
    resource_type VARCHAR(100) NOT NULL,
    resource_id UUID,
    details JSONB NOT NULL DEFAULT '{}',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_audit_log_actor ON audit_log (actor);
CREATE INDEX idx_audit_log_action ON audit_log (action);
CREATE INDEX idx_audit_log_resource ON audit_log (resource_type, resource_id);
CREATE INDEX idx_audit_log_created_at ON audit_log (created_at);

-- Add foreign key for hosts.location_id (deferred to avoid circular creation)
ALTER TABLE hosts ADD CONSTRAINT fk_hosts_location
    FOREIGN KEY (location_id) REFERENCES locations(id) ON DELETE SET NULL;

-- Add foreign key for environments.content_view_id
ALTER TABLE environments ADD CONSTRAINT fk_environments_content_view
    FOREIGN KEY (content_view_id) REFERENCES content_views(id) ON DELETE SET NULL;
