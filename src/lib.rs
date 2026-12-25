#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! SigmaOS curated software catalog & Flatpak/deb installer frontend (`SigmaOS-mintinstall`).
//!
//! Provides deterministic catalog parsing, keyword/category/backend search,
//! curated verified-pick ranking, and `--dry-run`/`--apply` install/remove
//! planning across `.deb` and Flatpak backends.

use std::fs;
use std::path::{Component, Path};

use thiserror::Error;

/// Errors returned by `SigmaOS-mintinstall`.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum MintInstallError {
    /// Input path contains `..` traversal.
    #[error("unsafe path rejected: {0}")]
    UnsafePath(String),

    /// Invalid package or application identifier.
    #[error("invalid identifier: {0}")]
    InvalidId(String),

    /// Malformed catalog record.
    #[error("catalog parse error: {0}")]
    CatalogParse(String),

    /// Requested catalog entry was not found.
    #[error("application '{0}' not found in catalog")]
    NotFound(String),

    /// I/O error.
    #[error("I/O error: {0}")]
    Io(String),
}

/// Supported software distribution backends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PackageBackend {
    /// Native `.deb` package managed via SigmaOS APT stack.
    Deb,
    /// Sandboxed Flatpak application.
    Flatpak,
}

impl PackageBackend {
    /// Parse backend identifier (`deb` or `flatpak`).
    pub fn parse(raw: &str) -> Result<Self, MintInstallError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "deb" => Ok(Self::Deb),
            "flatpak" => Ok(Self::Flatpak),
            other => Err(MintInstallError::CatalogParse(format!(
                "unsupported backend '{other}'"
            ))),
        }
    }

    /// Canonical string representation.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deb => "deb",
            Self::Flatpak => "flatpak",
        }
    }
}

/// A curated software catalog entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogEntry {
    /// Package name (`.deb`) or reverse-DNS app ID (`flatpak`).
    pub id: String,
    /// Human-readable display name.
    pub name: String,
    /// Distribution backend.
    pub backend: PackageBackend,
    /// Catalog category (e.g. `office`, `development`, `graphics`).
    pub category: String,
    /// Short one-line summary.
    pub summary: String,
    /// Available version.
    pub version: String,
    /// Whether the entry is publisher-verified.
    pub verified: bool,
}

/// Planned install or removal action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionPlan {
    /// Target entry ID.
    pub id: String,
    /// Backend (`deb` or `flatpak`).
    pub backend: PackageBackend,
    /// Action verb (`install` or `remove`).
    pub action: String,
    /// Command tokens that perform the action.
    pub command: Vec<String>,
    /// Whether execution was skipped due to `--dry-run`.
    pub dry_run: bool,
}

/// Validate that a path contains no `..` traversal components.
pub fn validate_safe_path(path: &Path) -> Result<(), MintInstallError> {
    for comp in path.components() {
        if matches!(comp, Component::ParentDir) {
            return Err(MintInstallError::UnsafePath(path.display().to_string()));
        }
    }
    Ok(())
}

/// Validate an application or package ID for a given backend.
pub fn validate_app_id(id: &str, backend: PackageBackend) -> Result<(), MintInstallError> {
    let trimmed = id.trim();
    if trimmed.is_empty() || trimmed.contains("..") || trimmed.chars().any(char::is_whitespace) {
        return Err(MintInstallError::InvalidId(trimmed.to_string()));
    }
    match backend {
        PackageBackend::Deb => {
            if trimmed.len() < 2
                || !trimmed.chars().all(|c| {
                    c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '+' | '-' | '.')
                })
            {
                return Err(MintInstallError::InvalidId(trimmed.to_string()));
            }
        }
        PackageBackend::Flatpak => {
            let segments: Vec<&str> = trimmed.split('.').collect();
            if segments.len() < 3 || segments.iter().any(|s| s.is_empty()) {
                return Err(MintInstallError::InvalidId(trimmed.to_string()));
            }
        }
    }
    Ok(())
}

/// Parse pipe-delimited catalog records (`id|name|backend|category|version|verified|summary`).
pub fn parse_catalog(input: &str) -> Result<Vec<CatalogEntry>, MintInstallError> {
    let mut entries = Vec::new();
    for (idx, raw) in input.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.splitn(7, '|').collect();
        if cols.len() != 7 {
            return Err(MintInstallError::CatalogParse(format!(
                "line {} expected 7 pipe-separated fields, found {}",
                idx + 1,
                cols.len()
            )));
        }
        let backend = PackageBackend::parse(cols[2])?;
        let id = cols[0].trim().to_string();
        validate_app_id(&id, backend)?;
        let verified = matches!(cols[5].trim(), "true" | "1" | "yes");
        entries.push(CatalogEntry {
            id,
            name: cols[1].trim().to_string(),
            backend,
            category: cols[3].trim().to_ascii_lowercase(),
            version: cols[4].trim().to_string(),
            verified,
            summary: cols[6].trim().to_string(),
        });
    }
    Ok(entries)
}

/// Search catalog entries by optional keyword, category, and backend, ranking verified entries first.
pub fn search_catalog<'a>(
    entries: &'a [CatalogEntry],
    query: Option<&str>,
    category: Option<&str>,
    backend: Option<PackageBackend>,
) -> Vec<&'a CatalogEntry> {
    let q_lower = query.map(|q| q.trim().to_ascii_lowercase());
    let cat_lower = category.map(|c| c.trim().to_ascii_lowercase());

    let mut matches: Vec<&CatalogEntry> = entries
        .iter()
        .filter(|e| {
            if let Some(b) = backend {
                if e.backend != b {
                    return false;
                }
            }
            if let Some(ref cat) = cat_lower {
                if !cat.is_empty() && e.category != *cat {
                    return false;
                }
            }
            if let Some(ref q) = q_lower {
                if !q.is_empty() {
                    let hay = format!(
                        "{} {} {} {}",
                        e.id.to_ascii_lowercase(),
                        e.name.to_ascii_lowercase(),
                        e.category,
                        e.summary.to_ascii_lowercase()
                    );
                    if !hay.contains(q) {
                        return false;
                    }
                }
            }
            true
        })
        .collect();

    matches.sort_by(|a, b| {
        b.verified
            .cmp(&a.verified)
            .then_with(|| a.name.cmp(&b.name))
    });
    matches
}

/// Plan an install or removal action for a catalog entry (and optionally log intent on `--apply`).
pub fn plan_action(
    entries: &[CatalogEntry],
    id: &str,
    install: bool,
    dry_run: bool,
    audit_log: Option<&Path>,
) -> Result<ActionPlan, MintInstallError> {
    if let Some(p) = audit_log {
        validate_safe_path(p)?;
    }
    let entry = entries
        .iter()
        .find(|e| e.id == id.trim())
        .ok_or_else(|| MintInstallError::NotFound(id.trim().to_string()))?;

    let verb = if install { "install" } else { "remove" };
    let command = match (entry.backend, install) {
        (PackageBackend::Deb, true) => vec![
            "sigmaos-apt".into(),
            "install".into(),
            "-y".into(),
            entry.id.clone(),
        ],
        (PackageBackend::Deb, false) => vec![
            "sigmaos-apt".into(),
            "remove".into(),
            "-y".into(),
            entry.id.clone(),
        ],
        (PackageBackend::Flatpak, true) => vec![
            "flatpak".into(),
            "install".into(),
            "--noninteractive".into(),
            "flathub".into(),
            entry.id.clone(),
        ],
        (PackageBackend::Flatpak, false) => vec![
            "flatpak".into(),
            "uninstall".into(),
            "--noninteractive".into(),
            entry.id.clone(),
        ],
    };

    if !dry_run {
        if let Some(p) = audit_log {
            if let Some(parent) = p.parent() {
                if !parent.as_os_str().is_empty() {
                    fs::create_dir_all(parent).map_err(|e| MintInstallError::Io(e.to_string()))?;
                }
            }
            let line = format!(
                "{verb} {} ({}) -> {}\n",
                entry.id,
                entry.backend.as_str(),
                command.join(" ")
            );
            fs::write(p, line).map_err(|e| MintInstallError::Io(e.to_string()))?;
        }
    }

    Ok(ActionPlan {
        id: entry.id.clone(),
        backend: entry.backend,
        action: verb.into(),
        command,
        dry_run,
    })
}

/// Plan installation of a local `.deb` or `.flatpakref` package file (`captain` parity).
pub fn plan_local_package(file_path: &Path, dry_run: bool) -> Result<ActionPlan, MintInstallError> {
    validate_safe_path(file_path)?;
    if !file_path.is_file() {
        return Err(MintInstallError::NotFound(file_path.display().to_string()));
    }
    let ext = file_path
        .extension()
        .and_then(|s| s.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    let (backend, command) = match ext.as_str() {
        "deb" => (
            PackageBackend::Deb,
            vec![
                "sigmaos-apt".into(),
                "install".into(),
                "-y".into(),
                file_path.display().to_string(),
            ],
        ),
        "flatpakref" => (
            PackageBackend::Flatpak,
            vec![
                "flatpak".into(),
                "install".into(),
                "--noninteractive".into(),
                file_path.display().to_string(),
            ],
        ),
        other => {
            return Err(MintInstallError::CatalogParse(format!(
                "unsupported local package extension '.{other}'"
            )));
        }
    };

    Ok(ActionPlan {
        id: file_path.display().to_string(),
        backend,
        action: "install-local".into(),
        command,
        dry_run,
    })
}
