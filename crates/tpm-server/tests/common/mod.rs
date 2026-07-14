use std::sync::Arc;
use std::sync::OnceLock;
use tpm_server::api;
use tpm_server::config::*;
use tpm_server::entities::api_key;
use tpm_server::state::AppState;
use sea_orm::*;
use uuid::Uuid;

const MIGRATION_UP_SQL: &str = include_str!("../../migrations/20250101000000_init/up.sql");
const MIGRATION_SSH_SQL: &str =
    include_str!("../../migrations/20250715000000_add_ssh_columns/up.sql");

const ALL_TABLES: &[&str] = &[
    "host_installed_packages",
    "host_facts",
    "repo_packages",
    "content_view_packages",
    "errata_packages",
    "group_members",
    "location_proxies",
    "activation_key_usage",
    "composite_content_view_members",
    "hosts",
    "repos",
    "packages",
    "errata",
    "activation_keys",
    "groups",
    "locations",
    "content_views",
    "environments",
    "tasks",
    "task_spans",
    "environment_content_views",
    "composite_content_views",
    "audit_log",
    "api_keys",
];

static DB_URL: OnceLock<String> = OnceLock::new();

pub const TEST_API_KEY: &str = "test-api-key-00000000";

pub fn test_config(database_url: &str) -> Result<Config, Box<dyn std::error::Error>> {
    let url = url::Url::parse(database_url)?;
    let user = url.username().to_string();
    let password = match url.password() {
        Some(p) => p.to_string(),
        None => String::new(),
    };
    let host = match url.host_str() {
        Some(h) => h.to_string(),
        None => "localhost".to_string(),
    };
    let port = url.port().map_or(5432, |p| p);
    let name = url.path().trim_start_matches('/').to_string();

    Ok(Config {
        database: DatabaseConfig {
            host,
            port,
            name,
            user,
            password,
            pool: PoolConfig {
                max_connections: 5,
                min_connections: 1,
                idle_timeout: "300s".to_string(),
            },
        },
        server: ServerConfig {
            listen: "127.0.0.1:0".to_string(),
        },
        content_store: ContentStoreConfig {
            max_blob_size: "100mb".to_string(),
        },
        ssh: SshConfig {
            pool_size: 1,
            timeout: "5s".to_string(),
        },
        openbao: OpenBaoConfig {
            address: "http://localhost:8200".to_string(),
            token: "test".to_string(),
        },
        hosts: HostsConfig {
            fact_refresh_interval: "1h".to_string(),
            unreachable_threshold: 3,
        },
        tasks: TasksConfig {
            fast_workers: 1,
            slow_workers: 1,
            default_timeout: "30s".to_string(),
        },
        errata: ErrataConfig { sources: vec![] },
        webhook: WebhookConfig {
            url: "http://localhost:9999/hook".to_string(),
            secret: "test-secret".to_string(),
        },
    })
}

async fn ensure_schema(db: &sea_orm::DatabaseConnection) {
    static MIGRATED: OnceLock<()> = OnceLock::new();
    if MIGRATED.get().is_some() {
        return;
    }
    for stmt in split_statements(MIGRATION_UP_SQL) {
        let modified = stmt
            .replacen("CREATE TABLE ", "CREATE TABLE IF NOT EXISTS ", 1)
            .replacen("CREATE INDEX ", "CREATE INDEX IF NOT EXISTS ", 1)
            .replacen(
                "CREATE UNIQUE INDEX ",
                "CREATE UNIQUE INDEX IF NOT EXISTS ",
                1,
            );
        let _ = db.execute_unprepared(&modified).await;
    }
    for stmt in split_statements(MIGRATION_SSH_SQL) {
        let _ = db.execute_unprepared(&stmt).await;
    }
    MIGRATED.set(()).ok();
}

async fn seed_test_api_key(db: &sea_orm::DatabaseConnection) {
    let key_hash = {
        use sha2::Digest;
        let mut hasher = sha2::Sha256::new();
        hasher.update(TEST_API_KEY.as_bytes());
        hex::encode(hasher.finalize())
    };

    let existing = api_key::Entity::find()
        .filter(api_key::Column::KeyHash.eq(&key_hash))
        .one(db)
        .await;

    if let Ok(Some(_)) = existing {
        return;
    }

    let model = api_key::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set("test-key".to_string()),
        key_hash: Set(key_hash),
        key_prefix: Set(TEST_API_KEY[..8].to_string()),
        scopes: Set(vec!["*".to_string()]),
        expires_at: Set(None),
        revoked_at: Set(None),
        created_at: Set(chrono::Utc::now().into()),
    };

    let _ = model.insert(db).await;
}

pub async fn setup() -> Result<AppState, Box<dyn std::error::Error>> {
    let database_url = std::env::var("DATABASE_URL")
        .map_err(|_| "DATABASE_URL must be set for integration tests")?;

    let url_owned = DB_URL.get_or_init(|| database_url.clone()).clone();

    let db = sea_orm::Database::connect(&url_owned).await?;

    ensure_schema(&db).await;

    truncate_all(&db).await;

    seed_test_api_key(&db).await;

    let config = test_config(&url_owned)?;
    let ssh_pool = Arc::new(tpm_server::ssh::pool::SshPool::new(
        std::path::PathBuf::from("/dev/null"),
        1,
    ));
    Ok(AppState {
        config: Arc::new(config),
        db,
        ssh_pool,
    })
}

pub async fn truncate_all(db: &sea_orm::DatabaseConnection) {
    for table in ALL_TABLES {
        let sql = format!("TRUNCATE TABLE {} CASCADE", table);
        let _ = db.execute_unprepared(&sql).await;
    }
}

pub fn test_app(state: AppState) -> axum::Router {
    api::router(state)
}

fn split_statements(sql: &str) -> Vec<&str> {
    let mut statements = Vec::new();
    let mut current_start: Option<usize> = None;
    let mut in_line_comment = false;

    let bytes = sql.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        let ch = bytes[i] as char;

        if in_line_comment {
            if ch == '\n' {
                in_line_comment = false;
                current_start = None;
            }
            i += 1;
            continue;
        }

        if current_start.is_none() {
            if ch == '-' && i + 1 < bytes.len() && bytes[i + 1] == b'-' {
                in_line_comment = true;
                i += 2;
                continue;
            }
            if ch.is_alphabetic() {
                current_start = Some(i);
            }
            i += 1;
            continue;
        }

        if ch == ';' {
            if let Some(start) = current_start.take() {
                let stmt = sql[start..i + 1].trim();
                if !stmt.is_empty() {
                    statements.push(sql[start..i + 1].trim_end());
                }
            }
        }

        i += 1;
    }

    statements
}
