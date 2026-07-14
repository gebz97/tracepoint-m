use crate::entities::repo;
use crate::ssh::exec;
use std::path::Path;

pub struct RepoDeployment {
    pub repo_file_name: String,
    pub repo_file_content: String,
    pub apply_command: String,
}

pub fn generate_repo_config(
    os_family: &str,
    repos: &[repo::Model],
) -> Vec<RepoDeployment> {
    let family = os_family.to_lowercase();
    let mut deployments = Vec::new();

    if family == "redhat" || family == "rhel" || family == "centos" || family == "fedora" {
        let mut content = String::from("[tpm-managed]\n");
        content.push_str("name=TPM Managed Repositories\n");
        content.push_str("enabled=1\n");
        content.push_str("gpgcheck=0\n");

        for r in repos {
            content.push_str(&format!(
                "\n[tpm-{}]\nname={}\nbaseurl={}\nenabled=1\ngpgcheck=0\n",
                r.name, r.name, r.url
            ));
        }

        deployments.push(RepoDeployment {
            repo_file_name: "tpm-managed.repo".to_string(),
            repo_file_content: content,
            apply_command: "dnf makecache --timer 2>/dev/null || yum makecache --timer 2>/dev/null".to_string(),
        });
    } else if family == "debian" || family == "ubuntu" {
        let mut lines = Vec::new();
        for r in repos {
            lines.push(format!("deb {} {}", r.url, "stable"));
        }

        deployments.push(RepoDeployment {
            repo_file_name: "tpm-managed.list".to_string(),
            repo_file_content: lines.join("\n") + "\n",
            apply_command: "apt-get update -qq 2>/dev/null".to_string(),
        });
    } else if family == "suse" || family == "opensuse" || family == "sles" {
        let mut content = String::new();
        for r in repos {
            content.push_str(&format!(
                "[tpm-{}]\nname={}\nbaseurl={}\nenabled=1\ngpgcheck=0\ntype=rpm-md\n\n",
                r.name, r.name, r.url
            ));
        }

        deployments.push(RepoDeployment {
            repo_file_name: "tpm-managed.repo".to_string(),
            repo_file_content: content,
            apply_command: "zypper --non-interactive refresh".to_string(),
        });
    }

    deployments
}

pub async fn deploy_to_host(
    host: &crate::entities::host::Model,
    key_path: &Path,
    deployments: &[RepoDeployment],
) -> Result<Vec<String>, crate::ssh::SshError> {
    let port = match host.ssh_port {
        Some(v) => v as u16,
        None => 22,
    };
    let user = match host.ssh_user.as_deref() {
        Some(v) => v,
        None => "root",
    };
    let ip = match host.ip_address.as_deref() {
        Some(ip) if !ip.is_empty() => ip,
        _ => return Err(crate::ssh::SshError::Connection("no IP address".to_string())),
    };

    let family = host.os_family.to_lowercase();
    let dest_dir = if family == "debian" || family == "ubuntu" {
        "/etc/apt/sources.list.d"
    } else if family == "suse" || family == "opensuse" || family == "sles" {
        "/etc/zypp/repos.d"
    } else {
        "/etc/yum.repos.d"
    };

    let mut results = Vec::new();

    for d in deployments {
        let write_cmd = format!(
            "cat > {}/{} << 'TPM_EOF'\n{}TPM_EOF",
            dest_dir,
            d.repo_file_name,
            d.repo_file_content
        );

        let result = exec(ip, port, user, key_path, &write_cmd).await?;
        if result.exit_status != Some(0) {
            let stderr = String::from_utf8_lossy(&result.stderr);
            results.push(format!(
                "write {} failed (exit {:?}): {}",
                d.repo_file_name, result.exit_status, stderr
            ));
            continue;
        }

        let apply_result = exec(ip, port, user, key_path, &d.apply_command).await?;
        if apply_result.exit_status == Some(0) {
            results.push(format!("{} deployed and applied", d.repo_file_name));
        } else {
            let stderr = String::from_utf8_lossy(&apply_result.stderr);
            results.push(format!(
                "{} written but apply failed (exit {:?}): {}",
                d.repo_file_name, apply_result.exit_status, stderr
            ));
        }
    }

    Ok(results)
}
