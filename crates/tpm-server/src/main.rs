use std::path::PathBuf;
use std::sync::Arc;
use tracing::info;
use tracing_subscriber::EnvFilter;

use clap::{Parser, Subcommand};
use tpm_server::config::Config;
use tpm_server::db;
use tpm_server::state::AppState;

#[derive(Parser)]
#[command(name = "tpm-server", version, about = "Tracepoint server")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Init,
    Migrate {
        #[arg(short, long, default_value = "config/config.yaml")]
        config: PathBuf,
    },
    Start {
        #[arg(short, long, default_value = "config/config.yaml")]
        config: PathBuf,
    },
    Stop,
}

fn init_logging() {
    tracing_subscriber::fmt()
        .with_env_filter(
            match EnvFilter::try_from_default_env() {
                Ok(f) => f,
                Err(_) => EnvFilter::new("info"),
            },
        )
        .init();
}

fn parse_duration_secs(s: &str) -> u64 {
    let trimmed = s.trim();
    if trimmed.ends_with('h') {
        let mut val = 3600u64;
        if let Ok(n) = trimmed.trim_end_matches('h').trim().parse::<u64>() {
            val = n * 3600;
        }
        val
    } else if trimmed.ends_with('m') {
        let mut val = 60u64;
        if let Ok(n) = trimmed.trim_end_matches('m').trim().parse::<u64>() {
            val = n * 60;
        }
        val
    } else if trimmed.ends_with('s') {
        let mut val = 60u64;
        if let Ok(n) = trimmed.trim_end_matches('s').trim().parse::<u64>() {
            val = n;
        }
        val
    } else {
        let mut val = 3600u64;
        if let Ok(n) = trimmed.parse::<u64>() {
            val = n;
        }
        val
    }
}

async fn cmd_init() -> Result<(), Box<dyn std::error::Error>> {
    let root = tpm_server::config::Config::bundle_root();
    info!(root = %root.display(), "initializing tracepoint");

    let data_dir = root.join("data");
    let pg_dir = data_dir.join("pgsql18");
    let cas_dir = data_dir.join("server").join("cas");
    let bao_dir = data_dir.join("openbao");
    let config_dir = root.join("config");
    let log_dir = root.join("log");

    for dir in [&data_dir, &pg_dir, &cas_dir, &bao_dir, &config_dir, &log_dir] {
        std::fs::create_dir_all(dir)?;
    }

    if !config_dir.join("config.yaml").exists() {
        let template = root.join("configs").join("config.yaml");
        if template.exists() {
            std::fs::copy(&template, config_dir.join("config.yaml"))?;
            info!("wrote config/config.yaml from template — edit before starting");
        } else {
            info!("no configs/config.yaml template found — create config/config.yaml manually");
        }
    }

    if !config_dir.join("ssh_host_key").exists() {
        let ssh_keygen = root.join("pg").join("bin").join("ssh-keygen");
        if ssh_keygen.exists() {
            std::process::Command::new(&ssh_keygen)
                .args([
                    "-t", "ed25519",
                    "-f", config_dir.join("ssh_host_key").to_string_lossy().as_ref(),
                    "-N", "",
                    "-C", "tpm@localhost",
                ])
                .output()?;
            info!("generated SSH keypair");
        } else {
            info!("ssh-keygen not found in bundle — skipping SSH key generation");
        }
    }

    let pg_ctl = root.join("pg").join("bin").join("pg_ctl");
    let pg_isready = root.join("pg").join("bin").join("pg_isready");
    let psql = root.join("pg").join("bin").join("psql");

    if pg_ctl.exists() && !pg_dir.join("PG_VERSION").exists() {
        info!("initializing PostgreSQL data directory");
        std::process::Command::new(&pg_ctl)
            .args([
                "initdb",
                "-D", pg_dir.to_string_lossy().as_ref(),
                "--encoding=UTF8",
                "--locale=C",
            ])
            .output()?;

        let hba = pg_dir.join("pg_hba.conf");
        let mut hba_content = std::fs::read_to_string(&hba)?;
        hba_content.push_str("\nhost all tpm 127.0.0.1/32 trust\n");
        hba_content.push_str("\nhost all openbao 127.0.0.1/32 trust\n");
        std::fs::write(&hba, hba_content)?;

        let log_file = log_dir.join("pgsql18.log");
        std::process::Command::new(&pg_ctl)
            .args([
                "-D", pg_dir.to_string_lossy().as_ref(),
                "-l", log_file.to_string_lossy().as_ref(),
                "start",
            ])
            .output()?;

        let mut retries = 30;
        loop {
            let ready = std::process::Command::new(&pg_isready)
                .args(["-h", "127.0.0.1", "-p", "5432"])
                .output();
            if let Ok(out) = ready
                && out.status.success()
            {
                break;
            }
            retries -= 1;
            if retries == 0 {
                return Err("PostgreSQL startup timeout".into());
            }
            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        }

        let _db_url = "postgres://127.0.0.1:5432/postgres";
        let create_user =
            "DO $$ BEGIN IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'tpm') THEN CREATE USER tpm WITH PASSWORD 'changeme'; END IF; END $$;".to_string();
        std::process::Command::new(&psql)
            .args(["-h", "127.0.0.1", "-p", "5432", "-U", "postgres", "-c", &create_user])
            .output()?;

        let create_db =
            "SELECT 'CREATE DATABASE tpm OWNER tpm' WHERE NOT EXISTS (SELECT FROM pg_database WHERE datname = 'tpm')\\gexec".to_string();
        std::process::Command::new(&psql)
            .args(["-h", "127.0.0.1", "-p", "5432", "-U", "postgres", "-c", &create_db])
            .output()?;

        std::process::Command::new(&pg_ctl)
            .args([
                "-D", pg_dir.to_string_lossy().as_ref(),
                "-m", "fast",
                "stop",
            ])
            .output()?;

        info!("PostgreSQL initialized");
    }

    info!("initialization complete");
    Ok(())
}

async fn cmd_migrate(config_path: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::load(config_path)?;
    let sql_pool = sqlx::PgPool::connect(&config.database_url()).await?;
    let migrator = sqlx::migrate!("./migrations");
    migrator.run(&sql_pool).await?;
    info!("migrations complete");
    Ok(())
}

async fn cmd_start(config_path: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::load(config_path)?;

    let sql_pool = sqlx::PgPool::connect(&config.database_url()).await?;
    let migrator = sqlx::migrate!("./migrations");
    migrator.run(&sql_pool).await?;
    info!("migrations complete");

    let db_conn = db::create_pool(&config).await?;

    let ssh_pool = Arc::new(tpm_server::ssh::pool::SshPool::new(
        config.ssh_key_path(),
        config.ssh.pool_size as usize,
    ));

    let listen_addr = config.server.listen.clone();
    let state = AppState {
        config: Arc::new(config.clone()),
        db: db_conn,
        ssh_pool,
    };

    let health_checker = tpm_server::ssh::health::HealthChecker::new(
        state.db.clone(),
        config.ssh_key_path(),
    );

    let checker = health_checker;
    tokio::spawn(async move {
        checker.run(60).await;
    });

    let fact_refresher = tpm_server::ssh::fact_refresher::FactRefresher::new(
        state.db.clone(),
        config.ssh_key_path(),
    );

    let refresh_secs = parse_duration_secs(&config.hosts.fact_refresh_interval);
    let refresher = fact_refresher;
    tokio::spawn(async move {
        refresher.run(refresh_secs).await;
    });

    let app = tpm_server::api::router(state);

    let pid_file = config.pid_file();
    std::fs::write(&pid_file, std::process::id().to_string())?;

    let listener = tokio::net::TcpListener::bind(&listen_addr).await?;
    info!(address = %listen_addr, "server listening");
    axum::serve(listener, app).await?;

    let _ = std::fs::remove_file(&pid_file);
    Ok(())
}

fn cmd_stop() -> Result<(), Box<dyn std::error::Error>> {
    let pid_file = tpm_server::config::Config::bundle_root()
        .join("data")
        .join("tpm-server.pid");
    let content = std::fs::read_to_string(&pid_file)?;
    let pid: u32 = content.trim().parse()?;
    info!(pid = pid, "stopping server");
    unsafe {
        libc::kill(pid as i32, libc::SIGTERM);
    }
    let _ = std::fs::remove_file(&pid_file);
    info!("server stopped");
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init => {
            init_logging();
            cmd_init().await
        }
        Commands::Migrate { config } => {
            init_logging();
            cmd_migrate(&config).await
        }
        Commands::Start { config } => {
            init_logging();
            cmd_start(&config).await
        }
        Commands::Stop => {
            init_logging();
            cmd_stop()
        }
    }
}
