use serde::{Deserialize, Serialize};

// --- Hosts ---

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum HostStatus {
    Active,
    Unreachable,
    Stale,
}

impl From<String> for HostStatus {
    fn from(s: String) -> Self {
        match s.as_str() {
            "active" => HostStatus::Active,
            "unreachable" => HostStatus::Unreachable,
            "stale" => HostStatus::Stale,
            _ => HostStatus::Active,
        }
    }
}

impl From<HostStatus> for String {
    fn from(s: HostStatus) -> String {
        match s {
            HostStatus::Active => "active".to_string(),
            HostStatus::Unreachable => "unreachable".to_string(),
            HostStatus::Stale => "stale".to_string(),
        }
    }
}

// --- Errata ---

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ErrataSeverity {
    Critical,
    Important,
    Moderate,
    Low,
    Unknown,
}

impl From<String> for ErrataSeverity {
    fn from(s: String) -> Self {
        match s.as_str() {
            "critical" => ErrataSeverity::Critical,
            "important" => ErrataSeverity::Important,
            "moderate" => ErrataSeverity::Moderate,
            "low" => ErrataSeverity::Low,
            _ => ErrataSeverity::Unknown,
        }
    }
}

impl From<ErrataSeverity> for String {
    fn from(s: ErrataSeverity) -> String {
        match s {
            ErrataSeverity::Critical => "critical".to_string(),
            ErrataSeverity::Important => "important".to_string(),
            ErrataSeverity::Moderate => "moderate".to_string(),
            ErrataSeverity::Low => "low".to_string(),
            ErrataSeverity::Unknown => "unknown".to_string(),
        }
    }
}

// --- Tasks ---

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TaskStatus {
    Queued,
    Running,
    Completed,
    Failed,
    Cancelled,
}

impl From<String> for TaskStatus {
    fn from(s: String) -> Self {
        match s.as_str() {
            "queued" => TaskStatus::Queued,
            "running" => TaskStatus::Running,
            "completed" => TaskStatus::Completed,
            "failed" => TaskStatus::Failed,
            "cancelled" => TaskStatus::Cancelled,
            _ => TaskStatus::Queued,
        }
    }
}

impl From<TaskStatus> for String {
    fn from(s: TaskStatus) -> String {
        match s {
            TaskStatus::Queued => "queued".to_string(),
            TaskStatus::Running => "running".to_string(),
            TaskStatus::Completed => "completed".to_string(),
            TaskStatus::Failed => "failed".to_string(),
            TaskStatus::Cancelled => "cancelled".to_string(),
        }
    }
}

// --- Content View ---

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ContentViewStatus {
    Draft,
    Published,
}

impl From<String> for ContentViewStatus {
    fn from(s: String) -> Self {
        match s.as_str() {
            "draft" => ContentViewStatus::Draft,
            "published" => ContentViewStatus::Published,
            _ => ContentViewStatus::Draft,
        }
    }
}

impl From<ContentViewStatus> for String {
    fn from(s: ContentViewStatus) -> String {
        match s {
            ContentViewStatus::Draft => "draft".to_string(),
            ContentViewStatus::Published => "published".to_string(),
        }
    }
}

// --- Package type ---

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PackageType {
    Rpm,
    Deb,
}

impl From<String> for PackageType {
    fn from(s: String) -> Self {
        match s.as_str() {
            "rpm" => PackageType::Rpm,
            "deb" => PackageType::Deb,
            _ => PackageType::Rpm,
        }
    }
}

impl From<PackageType> for String {
    fn from(s: PackageType) -> String {
        match s {
            PackageType::Rpm => "rpm".to_string(),
            PackageType::Deb => "deb".to_string(),
        }
    }
}

// --- Repo type ---

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RepoType {
    Rpm,
    Deb,
}

impl From<String> for RepoType {
    fn from(s: String) -> Self {
        match s.as_str() {
            "rpm" => RepoType::Rpm,
            "deb" => RepoType::Deb,
            _ => RepoType::Rpm,
        }
    }
}

impl From<RepoType> for String {
    fn from(s: RepoType) -> String {
        match s {
            RepoType::Rpm => "rpm".to_string(),
            RepoType::Deb => "deb".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_host_status_roundtrip() {
        let cases = vec![
            ("active", HostStatus::Active),
            ("unreachable", HostStatus::Unreachable),
            ("stale", HostStatus::Stale),
        ];
        for (s, expected) in cases {
            assert_eq!(HostStatus::from(s.to_string()), expected);
            let back: String = expected.into();
            assert_eq!(back, s);
        }
    }

    #[test]
    fn test_host_status_unknown_defaults_to_active() {
        assert_eq!(HostStatus::from("bogus".to_string()), HostStatus::Active);
    }

    #[test]
    fn test_errata_severity_roundtrip() {
        let cases = vec![
            ("critical", ErrataSeverity::Critical),
            ("important", ErrataSeverity::Important),
            ("moderate", ErrataSeverity::Moderate),
            ("low", ErrataSeverity::Low),
            ("unknown", ErrataSeverity::Unknown),
        ];
        for (s, expected) in cases {
            assert_eq!(ErrataSeverity::from(s.to_string()), expected);
            let back: String = expected.into();
            assert_eq!(back, s);
        }
    }

    #[test]
    fn test_errata_severity_unknown_string() {
        assert_eq!(
            ErrataSeverity::from("garbage".to_string()),
            ErrataSeverity::Unknown
        );
    }

    #[test]
    fn test_task_status_roundtrip() {
        let cases = vec![
            ("queued", TaskStatus::Queued),
            ("running", TaskStatus::Running),
            ("completed", TaskStatus::Completed),
            ("failed", TaskStatus::Failed),
            ("cancelled", TaskStatus::Cancelled),
        ];
        for (s, expected) in cases {
            assert_eq!(TaskStatus::from(s.to_string()), expected);
            let back: String = expected.into();
            assert_eq!(back, s);
        }
    }

    #[test]
    fn test_task_status_unknown_defaults_to_queued() {
        assert_eq!(TaskStatus::from("nope".to_string()), TaskStatus::Queued);
    }

    #[test]
    fn test_content_view_status_roundtrip() {
        assert_eq!(
            ContentViewStatus::from("draft".to_string()),
            ContentViewStatus::Draft
        );
        assert_eq!(
            ContentViewStatus::from("published".to_string()),
            ContentViewStatus::Published
        );
        let d: String = ContentViewStatus::Draft.into();
        assert_eq!(d, "draft");
        let p: String = ContentViewStatus::Published.into();
        assert_eq!(p, "published");
    }

    #[test]
    fn test_content_view_status_unknown_defaults_to_draft() {
        assert_eq!(
            ContentViewStatus::from("x".to_string()),
            ContentViewStatus::Draft
        );
    }

    #[test]
    fn test_package_type_roundtrip() {
        assert_eq!(PackageType::from("rpm".to_string()), PackageType::Rpm);
        assert_eq!(PackageType::from("deb".to_string()), PackageType::Deb);
        let r: String = PackageType::Rpm.into();
        assert_eq!(r, "rpm");
        let d: String = PackageType::Deb.into();
        assert_eq!(d, "deb");
    }

    #[test]
    fn test_package_type_unknown_defaults_to_rpm() {
        assert_eq!(PackageType::from("msi".to_string()), PackageType::Rpm);
    }

    #[test]
    fn test_repo_type_roundtrip() {
        assert_eq!(RepoType::from("rpm".to_string()), RepoType::Rpm);
        assert_eq!(RepoType::from("deb".to_string()), RepoType::Deb);
        let r: String = RepoType::Rpm.into();
        assert_eq!(r, "rpm");
        let d: String = RepoType::Deb.into();
        assert_eq!(d, "deb");
    }

    #[test]
    fn test_repo_type_unknown_defaults_to_rpm() {
        assert_eq!(RepoType::from("arch".to_string()), RepoType::Rpm);
    }
}
