//! Update Manager
//!
//! System update management inspired by Linux Mint's mintupdate, supporting
//! kernel updates, package updates, security patches, and version management.

use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

/// Update level (matching Linux Mint's classification)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum UpdateLevel {
    Safety = 1,
    Recommended = 2,
    Feature = 3,
    Unstable = 4,
}

impl UpdateLevel {
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "safety" => Some(UpdateLevel::Safety),
            "recommended" => Some(UpdateLevel::Recommended),
            "feature" => Some(UpdateLevel::Feature),
            "unstable" => Some(UpdateLevel::Unstable),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            UpdateLevel::Safety => "Safety",
            UpdateLevel::Recommended => "Recommended",
            UpdateLevel::Feature => "Feature",
            UpdateLevel::Unstable => "Unstable",
        }
    }
}

/// Update category
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateCategory {
    Kernel,
    Security,
    Bugfix,
    Feature,
    Dependency,
}

impl UpdateCategory {
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "kernel" => Some(UpdateCategory::Kernel),
            "security" => Some(UpdateCategory::Security),
            "bugfix" => Some(UpdateCategory::Bugfix),
            "feature" => Some(UpdateCategory::Feature),
            "dependency" => Some(UpdateCategory::Dependency),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            UpdateCategory::Kernel => "Kernel",
            UpdateCategory::Security => "Security",
            UpdateCategory::Bugfix => "Bugfix",
            UpdateCategory::Feature => "Feature",
            UpdateCategory::Dependency => "Dependency",
        }
    }
}

/// Update package information
#[derive(Debug, Clone)]
pub struct UpdatePackage {
    pub name: String,
    pub old_version: String,
    pub new_version: String,
    pub level: UpdateLevel,
    pub category: UpdateCategory,
    pub size: u64,
    pub description: String,
    pub source: String,
    pub is_security: bool,
    pub timestamp: u64,
}

impl UpdatePackage {
    pub fn new(
        name: String,
        old_version: String,
        new_version: String,
        level: UpdateLevel,
        category: UpdateCategory,
    ) -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        Self {
            name,
            old_version,
            new_version,
            level,
            category,
            size: 0,
            description: String::new(),
            source: "unknown".to_string(),
            is_security: category == UpdateCategory::Security,
            timestamp,
        }
    }

    pub fn set_size(&mut self, size: u64) {
        self.size = size;
    }

    pub fn set_description(&mut self, desc: String) {
        self.description = desc;
    }

    pub fn set_source(&mut self, source: String) {
        self.source = source;
    }

    pub fn mark_security(&mut self) {
        self.is_security = true;
    }
}

/// Update manager configuration
#[derive(Debug, Clone)]
pub struct UpdateConfig {
    pub auto_check: bool,
    pub auto_install_safety: bool,
    pub auto_install_recommended: bool,
    pub auto_install_security: bool,
    pub check_interval_hours: u32,
    pub notify_updates: bool,
    pub blacklist: Vec<String>,
}

impl Default for UpdateConfig {
    fn default() -> Self {
        Self {
            auto_check: true,
            auto_install_safety: true,
            auto_install_recommended: false,
            auto_install_security: true,
            check_interval_hours: 24,
            notify_updates: true,
            blacklist: Vec::new(),
        }
    }
}

/// Update manager
#[derive(Debug)]
pub struct UpdateManager {
    available_updates: HashMap<String, UpdatePackage>,
    installed_updates: Vec<String>,
    config: UpdateConfig,
    update_count: u32,
    security_count: u32,
}

impl UpdateManager {
    pub fn new() -> Self {
        Self {
            available_updates: HashMap::new(),
            installed_updates: Vec::new(),
            config: UpdateConfig::default(),
            update_count: 0,
            security_count: 0,
        }
    }

    pub fn with_config(config: UpdateConfig) -> Self {
        Self {
            available_updates: HashMap::new(),
            installed_updates: Vec::new(),
            config,
            update_count: 0,
            security_count: 0,
        }
    }

    /// Set configuration
    pub fn set_config(&mut self, config: UpdateConfig) {
        self.config = config;
    }

    /// Get configuration
    pub fn get_config(&self) -> &UpdateConfig {
        &self.config
    }

    /// Add a blacklist entry
    pub fn add_blacklist(&mut self, package: String) {
        if !self.config.blacklist.contains(&package) {
            self.config.blacklist.push(package);
        }
    }

    /// Remove a blacklist entry
    pub fn remove_blacklist(&mut self, package: &str) {
        self.config.blacklist.retain(|p| p != package);
    }

    /// Check for updates via checkupdates/pacman -Qu.
    ///
    /// Parses `name old_version -> new_version` lines. Returns an
    /// empty list when no backend is available or no upgrades are
    /// pending — never fabricates update entries. Security
    /// classification cannot be determined from upgrade listings, so
    /// `is_security` stays false.
    pub fn check_updates(&mut self) -> Vec<&UpdatePackage> {
        self.available_updates.clear();

        for (name, old, new) in query_upgradable_packages() {
            if self.config.blacklist.iter().any(|b| b == &name) {
                continue;
            }
            let is_kernel =
                name == "linux" || name.starts_with("linux-") || name.contains("kernel");
            let (level, category) = if is_kernel {
                (UpdateLevel::Safety, UpdateCategory::Kernel)
            } else {
                (UpdateLevel::Recommended, UpdateCategory::Bugfix)
            };
            let update = UpdatePackage::new(name.clone(), old, new, level, category);
            self.available_updates.insert(name, update);
        }

        self.update_count = self.available_updates.len() as u32;
        self.security_count = self
            .available_updates
            .values()
            .filter(|u| u.is_security)
            .count() as u32;

        self.available_updates.values().collect()
    }

    /// Get all available updates
    pub fn get_updates(&self) -> Vec<&UpdatePackage> {
        self.available_updates.values().collect()
    }

    /// Get updates by level
    pub fn get_updates_by_level(&self, level: UpdateLevel) -> Vec<&UpdatePackage> {
        self.available_updates
            .values()
            .filter(|u| u.level == level)
            .collect()
    }

    /// Get security updates
    pub fn get_security_updates(&self) -> Vec<&UpdatePackage> {
        self.available_updates
            .values()
            .filter(|u| u.is_security)
            .collect()
    }

    /// Get kernel updates
    pub fn get_kernel_updates(&self) -> Vec<&UpdatePackage> {
        self.available_updates
            .values()
            .filter(|u| u.category == UpdateCategory::Kernel)
            .collect()
    }

    /// Install a specific pending update via `pacman -S --needed`.
    ///
    /// Returns `Err` when the package is not in the pending-updates set,
    /// pacman is unavailable, or the install exits non-zero. The package
    /// is only recorded as installed on success.
    pub fn install_update(&mut self, package_name: &str) -> Result<(), String> {
        if !self.available_updates.contains_key(package_name) {
            return Err(format!("Update {} not found", package_name));
        }

        let status = std::process::Command::new("pacman")
            .args(["-S", "--noconfirm", "--needed", package_name])
            .status()
            .map_err(|e| format!("pacman not available: {e}"))?;
        if !status.success() {
            return Err(format!("pacman failed for {}", package_name));
        }

        self.installed_updates.push(package_name.to_string());
        self.available_updates.remove(package_name);

        Ok(())
    }

    /// Install all safety updates; returns the number that succeeded.
    pub fn install_safety_updates(&mut self) -> usize {
        let safety_names: Vec<String> = self
            .available_updates
            .values()
            .filter(|u| u.level == UpdateLevel::Safety)
            .map(|u| u.name.clone())
            .collect();

        safety_names
            .iter()
            .filter(|name| self.install_update(name).is_ok())
            .count()
    }

    /// Install all security updates; returns the number that succeeded.
    pub fn install_security_updates(&mut self) -> usize {
        let security_names: Vec<String> = self
            .available_updates
            .values()
            .filter(|u| u.is_security)
            .map(|u| u.name.clone())
            .collect();

        security_names
            .iter()
            .filter(|name| self.install_update(name).is_ok())
            .count()
    }

    /// Install all updates; returns the number that succeeded.
    pub fn install_all_updates(&mut self) -> usize {
        let all_names: Vec<String> = self.available_updates.keys().cloned().collect();

        all_names
            .iter()
            .filter(|name| self.install_update(name).is_ok())
            .count()
    }

    /// Get statistics
    pub fn get_statistics(&self) -> UpdateStatistics {
        let total_size: u64 = self.available_updates.values().map(|u| u.size).sum();

        UpdateStatistics {
            total_updates: self.available_updates.len(),
            security_updates: self.security_count as usize,
            kernel_updates: self.get_kernel_updates().len(),
            safety_updates: self.get_updates_by_level(UpdateLevel::Safety).len(),
            recommended_updates: self.get_updates_by_level(UpdateLevel::Recommended).len(),
            feature_updates: self.get_updates_by_level(UpdateLevel::Feature).len(),
            total_size,
            blacklist_count: self.config.blacklist.len(),
            installed_count: self.installed_updates.len(),
        }
    }
}

impl Default for UpdateManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Parse one upgradable line: `name old_version -> new_version`
/// (checkupdates / `pacman -Qu` format).
fn parse_upgrade_line(line: &str) -> Option<(String, String, String)> {
    let (left, right) = line.split_once(" -> ")?;
    let mut toks = left.split_whitespace();
    let name = toks.next()?;
    let old = toks.next()?;
    Some((name.to_string(), old.to_string(), right.trim().to_string()))
}

/// Query upgradable packages.
///
/// Tries `checkupdates` (pacman-contrib) first, then `pacman -Qu`,
/// then `pacman checkupdates` (SigmaOS pacman bridge subcommand).
/// All emit `name old -> new` per line. Returns the first backend
/// that yields parsed rows; empty when nothing is upgradable or no
/// supported backend exists.
fn query_upgradable_packages() -> Vec<(String, String, String)> {
    const BACKENDS: &[(&str, &[&str])] = &[
        ("checkupdates", &[]),
        ("pacman", &["-Qu"]),
        ("pacman", &["checkupdates"]),
    ];
    for (bin, args) in BACKENDS {
        let Ok(o) = std::process::Command::new(bin).args(*args).output() else {
            continue;
        };
        if !o.status.success() {
            continue;
        }
        let rows: Vec<_> = String::from_utf8_lossy(&o.stdout)
            .lines()
            .filter_map(parse_upgrade_line)
            .collect();
        if !rows.is_empty() {
            return rows;
        }
    }
    Vec::new()
}

/// Update statistics
#[derive(Debug, Clone)]
pub struct UpdateStatistics {
    pub total_updates: usize,
    pub security_updates: usize,
    pub kernel_updates: usize,
    pub safety_updates: usize,
    pub recommended_updates: usize,
    pub feature_updates: usize,
    pub total_size: u64,
    pub blacklist_count: usize,
    pub installed_count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_upgrade_line_arrow_format() {
        // checkupdates / pacman -Qu emit `name old -> new`
        assert_eq!(
            parse_upgrade_line("linux 6.1-1 -> 6.2-1"),
            Some(("linux".into(), "6.1-1".into(), "6.2-1".into()))
        );
        assert_eq!(
            parse_upgrade_line("foo 1:2.0-1 [installed] -> 1:2.1-1"),
            Some(("foo".into(), "1:2.0-1".into(), "1:2.1-1".into()))
        );
        assert_eq!(parse_upgrade_line("not a update line"), None);
        assert_eq!(parse_upgrade_line(""), None);
    }

    #[test]
    fn test_update_level_from_str() {
        assert_eq!(UpdateLevel::parse("safety"), Some(UpdateLevel::Safety));
        assert_eq!(UpdateLevel::parse("unstable"), Some(UpdateLevel::Unstable));
    }

    #[test]
    fn test_update_category_from_str() {
        assert_eq!(
            UpdateCategory::parse("kernel"),
            Some(UpdateCategory::Kernel)
        );
        assert_eq!(
            UpdateCategory::parse("security"),
            Some(UpdateCategory::Security)
        );
    }

    #[test]
    fn test_update_package_creation() {
        let pkg = UpdatePackage::new(
            "test".to_string(),
            "1.0".to_string(),
            "2.0".to_string(),
            UpdateLevel::Recommended,
            UpdateCategory::Bugfix,
        );
        assert_eq!(pkg.name, "test");
        assert_eq!(pkg.level, UpdateLevel::Recommended);
    }

    #[test]
    fn test_update_manager_creation() {
        let manager = UpdateManager::new();
        assert_eq!(manager.get_updates().len(), 0);
    }

    #[test]
    fn test_check_updates_consistent() {
        // Result depends on the host's pacman state; whatever is returned
        // must be internally consistent and respect the blacklist.
        let mut manager = UpdateManager::new();
        let n = manager.check_updates().len();
        for u in &manager.get_updates() {
            assert!(!u.name.is_empty());
            assert_ne!(u.old_version, u.new_version);
        }
        assert_eq!(manager.get_updates().len(), n);
    }

    #[test]
    fn test_blacklist_excludes_updates() {
        let mut manager = UpdateManager::new();
        manager.check_updates();
        let names: Vec<String> = manager
            .get_updates()
            .iter()
            .map(|u| u.name.clone())
            .collect();
        if let Some(first) = names.first() {
            manager.add_blacklist(first.clone());
            manager.check_updates();
            assert!(!manager.get_updates().iter().any(|u| u.name == *first));
        }
    }

    #[test]
    fn test_install_update_unknown_package_fails() {
        let mut manager = UpdateManager::new();
        assert!(manager
            .install_update("definitely-not-a-real-pkg-xyz")
            .is_err());
    }

    #[test]
    fn test_blacklist() {
        let mut manager = UpdateManager::new();
        manager.add_blacklist("test".to_string());
        assert_eq!(manager.get_config().blacklist.len(), 1);
        manager.remove_blacklist("test");
        assert_eq!(manager.get_config().blacklist.len(), 0);
    }

    #[test]
    fn test_statistics() {
        let mut manager = UpdateManager::new();
        manager.check_updates();
        let stats = manager.get_statistics();
        assert_eq!(stats.total_updates, manager.get_updates().len());
    }
}
