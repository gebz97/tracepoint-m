use sea_orm::*;
use uuid::Uuid;

use crate::entities::{host, host_facts, host_installed_packages};
use crate::ssh::exec;
use std::path::Path;

#[derive(Debug)]
pub struct CollectedFacts {
    pub os_family: Option<String>,
    pub os_version: Option<String>,
    pub architecture: Option<String>,
    pub kernel_version: Option<String>,
    pub facts: Vec<(String, String)>,
    pub installed_packages: Vec<InstalledPackage>,
}

#[derive(Debug)]
pub struct InstalledPackage {
    pub name: String,
    pub version: String,
    pub release: Option<String>,
    pub epoch: Option<String>,
    pub arch: Option<String>,
    pub pkg_type: String,
}

pub async fn collect_facts(
    host: &host::Model,
    key_path: &Path,
) -> Result<CollectedFacts, crate::ssh::SshError> {
    let port = match host.ssh_port {
        Some(v) => v as u16,
        None => 22,
    };
    let user = match host.ssh_user.as_deref() {
        Some(v) => v,
        None => "root",
    };
    let ip = match host.ip_address.as_deref() {
        Some(v) => v,
        None => "",
    };

    let os_family = exec(
        ip, port, user, key_path,
        "cat /etc/os-release 2>/dev/null | grep ^ID= | cut -d= -f2 | tr -d '\"'",
    )
    .await?
    .stdout;

    let os_version = exec(
        ip, port, user, key_path,
        "cat /etc/os-release 2>/dev/null | grep ^VERSION_ID= | cut -d= -f2 | tr -d '\"'",
    )
    .await?
    .stdout;

    let architecture = exec(
        ip, port, user, key_path,
        "uname -m",
    )
    .await?
    .stdout;

    let kernel_version = exec(
        ip, port, user, key_path,
        "uname -r",
    )
    .await?
    .stdout;

    let hostname_fqdn = exec(
        ip, port, user, key_path,
        "hostname -f 2>/dev/null || hostname",
    )
    .await?
    .stdout;

    let uptime = exec(
        ip, port, user, key_path,
        "cat /proc/uptime 2>/dev/null | awk '{print $1}'",
    )
    .await?
    .stdout;

    let facts = vec![
        (
            "hostname_fqdn".to_string(),
            String::from_utf8_lossy(&hostname_fqdn).trim().to_string(),
        ),
        (
            "uptime_seconds".to_string(),
            String::from_utf8_lossy(&uptime).trim().to_string(),
        ),
    ];

    let installed_packages = collect_installed_packages(host, key_path).await?;

    Ok(CollectedFacts {
        os_family: Some(String::from_utf8_lossy(&os_family).trim().to_string()),
        os_version: Some(String::from_utf8_lossy(&os_version).trim().to_string()),
        architecture: Some(String::from_utf8_lossy(&architecture).trim().to_string()),
        kernel_version: Some(String::from_utf8_lossy(&kernel_version).trim().to_string()),
        facts,
        installed_packages,
    })
}

async fn collect_installed_packages(
    host: &host::Model,
    key_path: &Path,
) -> Result<Vec<InstalledPackage>, crate::ssh::SshError> {
    let port = match host.ssh_port {
        Some(v) => v as u16,
        None => 22,
    };
    let user = match host.ssh_user.as_deref() {
        Some(v) => v,
        None => "root",
    };
    let ip = match host.ip_address.as_deref() {
        Some(v) => v,
        None => "",
    };

    let os_family = host.os_family.to_lowercase();

    if os_family == "redhat" || os_family == "rhel" || os_family == "centos" || os_family == "fedora" {
        let result = exec(
            ip, port, user, key_path,
            "rpm -qa --queryformat '%{NAME}\t%{VERSION}\t%{RELEASE}\t%{EPOCH}\t%{ARCH}\n'",
        )
        .await?;

        let output = String::from_utf8_lossy(&result.stdout);
        let mut packages = Vec::new();

        for line in output.lines() {
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() >= 5 {
                packages.push(InstalledPackage {
                    name: parts[0].to_string(),
                    version: parts[1].to_string(),
                    release: Some(parts[2].to_string()),
                    epoch: Some(parts[3].to_string()),
                    arch: Some(parts[4].to_string()),
                    pkg_type: "rpm".to_string(),
                });
            }
        }

        Ok(packages)
    } else if os_family == "debian" || os_family == "ubuntu" {
        let result = exec(
            ip, port, user, key_path,
            "dpkg-query -W -f='${Package}\t${Version}\t${Architecture}\n'",
        )
        .await?;

        let output = String::from_utf8_lossy(&result.stdout);
        let mut packages = Vec::new();

        for line in output.lines() {
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() >= 3 {
                packages.push(InstalledPackage {
                    name: parts[0].to_string(),
                    version: parts[1].to_string(),
                    release: None,
                    epoch: None,
                    arch: Some(parts[2].to_string()),
                    pkg_type: "deb".to_string(),
                });
            }
        }

        Ok(packages)
    } else {
        Ok(Vec::new())
    }
}

pub async fn store_facts(
    db: &DatabaseConnection,
    host_id: Uuid,
    facts: &CollectedFacts,
) -> Result<(), DbErr> {
    host_facts::Entity::delete_many()
        .filter(host_facts::Column::HostId.eq(host_id))
        .exec(db)
        .await?;

    let now = chrono::Utc::now();

    for (key, value) in &facts.facts {
        let model = host_facts::ActiveModel {
            id: Set(Uuid::new_v4()),
            host_id: Set(host_id),
            fact_key: Set(key.clone()),
            fact_value: Set(value.clone()),
            collected_at: Set(now.into()),
        };
        model.insert(db).await?;
    }

    host_installed_packages::Entity::delete_many()
        .filter(host_installed_packages::Column::HostId.eq(host_id))
        .exec(db)
        .await?;

    for pkg in &facts.installed_packages {
        let model = host_installed_packages::ActiveModel {
            id: Set(Uuid::new_v4()),
            host_id: Set(host_id),
            name: Set(pkg.name.clone()),
            version: Set(pkg.version.clone()),
            release: Set(pkg.release.clone()),
            epoch: Set(pkg.epoch.clone()),
            arch: Set(pkg.arch.clone()),
            pkg_type: Set(pkg.pkg_type.clone()),
        };
        model.insert(db).await?;
    }

    Ok(())
}
