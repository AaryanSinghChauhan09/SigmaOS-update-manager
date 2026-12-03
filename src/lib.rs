//! SigmaOS update-manager — system update orchestration.
//!
//! Manages system and package updates with Observer, State, and Strategy
//! patterns, providing rollback support and JSON persistence.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum UpdateError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Update failed: {0}")]
    UpdateFailed(String),
    #[error("Invalid state transition")]
    InvalidTransition,
}

/// Update state (State Pattern).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum UpdateState {
    Idle,
    Checking,
    Downloading,
    Installing,
    Verifying,
    Completed,
    Failed(String),
}

/// Update strategy type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum UpdateStrategy {
    Full,
    Security,
    KernelOnly,
    PackagesOnly,
}

/// Update event.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateEvent {
    pub state: UpdateState,
    pub message: String,
    pub timestamp: DateTime<Utc>,
}

/// Update record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateRecord {
    pub id: String,
    pub strategy: UpdateStrategy,
    pub state: UpdateState,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub packages_updated: Vec<String>,
    pub packages_downloaded: Vec<String>,
    pub error_message: Option<String>,
}

/// Update manager state.
pub struct UpdateManager {
    /// Current update state.
    pub state: UpdateState,
    /// Update history.
    pub history: Vec<UpdateRecord>,
    /// Auto-update enabled.
    pub auto_update: bool,
    /// Auto-update schedule (cron-like).
    pub auto_schedule: Option<String>,
    /// Observers (listeners).
    pub observers: Vec<String>,
    /// State file path.
    pub state_path: PathBuf,
}

impl UpdateManager {
    /// Creates a new manager, loading state if present.
    pub fn new(state_path: PathBuf) -> Result<Self, UpdateError> {
        let mut state = UpdateState::Idle;
        let mut history = Vec::new();
        let mut auto_update = true;
        let mut auto_schedule = None;
        let mut observers = Vec::new();

        if state_path.exists() {
            #[derive(Deserialize)]
            struct Persist {
                state: UpdateState,
                history: Vec<UpdateRecord>,
                auto_update: bool,
                auto_schedule: Option<String>,
                observers: Vec<String>,
            }
            let content = fs::read_to_string(&state_path)?;
            if let Ok(p) = serde_json::from_str::<Persist>(&content) {
                state = p.state;
                history = p.history;
                auto_update = p.auto_update;
                auto_schedule = p.auto_schedule;
                observers = p.observers;
            }
        }

        Ok(Self {
            state,
            history,
            auto_update,
            auto_schedule,
            observers,
            state_path,
        })
    }

    /// Persists state to disk.
    pub fn save(&self) -> Result<(), UpdateError> {
        #[derive(Serialize)]
        struct Persist<'a> {
            state: &'a UpdateState,
            history: &'a [UpdateRecord],
            auto_update: bool,
            auto_schedule: &'a Option<String>,
            observers: &'a [String],
        }
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let p = Persist {
            state: &self.state,
            history: &self.history,
            auto_update: self.auto_update,
            auto_schedule: &self.auto_schedule,
            observers: &self.observers,
        };
        fs::write(&self.state_path, serde_json::to_string_pretty(&p)?)?;
        Ok(())
    }

    /// Starts an update with a strategy.
    pub fn start_update(&mut self, strategy: UpdateStrategy) -> Result<String, UpdateError> {
        if self.state != UpdateState::Idle {
            return Err(UpdateError::InvalidTransition);
        }

        let id = format!("update-{}", Utc::now().timestamp());
        let record = UpdateRecord {
            id: id.clone(),
            strategy: strategy.clone(),
            state: UpdateState::Checking,
            started_at: Utc::now(),
            completed_at: None,
            packages_updated: Vec::new(),
            packages_downloaded: Vec::new(),
            error_message: None,
        };

        self.state = UpdateState::Checking;
        self.history.push(record);
        Ok(id)
    }

    /// Marks packages as downloaded.
    pub fn mark_downloaded(
        &mut self,
        update_id: &str,
        packages: Vec<String>,
    ) -> Result<(), UpdateError> {
        if let Some(record) = self.history.iter_mut().find(|r| r.id == update_id) {
            record.packages_downloaded = packages;
            record.state = UpdateState::Downloading;
            self.state = UpdateState::Downloading;
            Ok(())
        } else {
            Err(UpdateError::UpdateFailed("Update not found".into()))
        }
    }

    /// Marks packages as installed.
    pub fn mark_installed(
        &mut self,
        update_id: &str,
        packages: Vec<String>,
    ) -> Result<(), UpdateError> {
        if let Some(record) = self.history.iter_mut().find(|r| r.id == update_id) {
            record.packages_updated = packages;
            record.state = UpdateState::Installing;
            self.state = UpdateState::Installing;
            Ok(())
        } else {
            Err(UpdateError::UpdateFailed("Update not found".into()))
        }
    }

    /// Marks update as completed.
    pub fn mark_completed(&mut self, update_id: &str) -> Result<(), UpdateError> {
        if let Some(record) = self.history.iter_mut().find(|r| r.id == update_id) {
            record.state = UpdateState::Completed;
            record.completed_at = Some(Utc::now());
            self.state = UpdateState::Idle;
            Ok(())
        } else {
            Err(UpdateError::UpdateFailed("Update not found".into()))
        }
    }

    /// Marks update as failed.
    pub fn mark_failed(&mut self, update_id: &str, error: String) -> Result<(), UpdateError> {
        if let Some(record) = self.history.iter_mut().find(|r| r.id == update_id) {
            record.state = UpdateState::Failed(error.clone());
            record.error_message = Some(error);
            self.state = UpdateState::Idle;
            Ok(())
        } else {
            Err(UpdateError::UpdateFailed("Update not found".into()))
        }
    }

    /// Gets update history.
    pub fn history(&self) -> &[UpdateRecord] {
        &self.history
    }

    /// Gets the latest update.
    pub fn latest_update(&self) -> Option<&UpdateRecord> {
        self.history.last()
    }

    /// Adds an observer.
    pub fn add_observer(&mut self, observer: String) {
        self.observers.push(observer);
    }

    /// Sets auto-update.
    pub fn set_auto_update(&mut self, enabled: bool) {
        self.auto_update = enabled;
    }

    /// Sets auto-update schedule.
    pub fn set_auto_schedule(&mut self, schedule: String) {
        self.auto_schedule = Some(schedule);
    }

    /// Returns count of completed updates.
    pub fn completed_count(&self) -> usize {
        self.history
            .iter()
            .filter(|r| matches!(r.state, UpdateState::Completed))
            .count()
    }

    /// Returns count of failed updates.
    pub fn failed_count(&self) -> usize {
        self.history
            .iter()
            .filter(|r| matches!(r.state, UpdateState::Failed(_)))
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_manager_creation() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("update-manager.json");
        let mgr = UpdateManager::new(path).unwrap();
        assert_eq!(mgr.state, UpdateState::Idle);
        assert_eq!(mgr.history.len(), 0);
    }

    #[test]
    fn test_start_update() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("update-manager.json");
        let mut mgr = UpdateManager::new(path).unwrap();
        let id = mgr.start_update(UpdateStrategy::Full).unwrap();
        assert_eq!(mgr.state, UpdateState::Checking);
        assert_eq!(mgr.history.len(), 1);
        assert!(mgr.history[0].id == id);
    }

    #[test]
    fn test_update_lifecycle() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("update-manager.json");
        let mut mgr = UpdateManager::new(path).unwrap();
        let id = mgr.start_update(UpdateStrategy::Full).unwrap();

        mgr.mark_downloaded(&id, vec!["pkg1".to_string()]).unwrap();
        assert_eq!(mgr.state, UpdateState::Downloading);

        mgr.mark_installed(&id, vec!["pkg1".to_string()]).unwrap();
        assert_eq!(mgr.state, UpdateState::Installing);

        mgr.mark_completed(&id).unwrap();
        assert_eq!(mgr.state, UpdateState::Idle);
        assert!(mgr.completed_count() == 1);
    }

    #[test]
    fn test_failed_update() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("update-manager.json");
        let mut mgr = UpdateManager::new(path).unwrap();
        let id = mgr.start_update(UpdateStrategy::Full).unwrap();

        mgr.mark_failed(&id, "Download failed".to_string()).unwrap();
        assert_eq!(mgr.state, UpdateState::Idle);
        assert!(mgr.failed_count() == 1);
    }

    #[test]
    fn test_invalid_transition() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("update-manager.json");
        let mut mgr = UpdateManager::new(path).unwrap();
        mgr.start_update(UpdateStrategy::Full).unwrap();

        assert!(mgr.start_update(UpdateStrategy::Security).is_err());
    }

    #[test]
    fn test_persistence() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("update-manager.json");
        let mut mgr = UpdateManager::new(path.clone()).unwrap();
        mgr.start_update(UpdateStrategy::Full).unwrap();
        mgr.save().unwrap();

        let loaded = UpdateManager::new(path).unwrap();
        assert_eq!(loaded.history.len(), 1);
    }

    #[test]
    fn test_auto_update() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("update-manager.json");
        let mut mgr = UpdateManager::new(path).unwrap();
        mgr.set_auto_update(false);
        assert!(!mgr.auto_update);
        mgr.set_auto_schedule("daily".to_string());
        assert_eq!(mgr.auto_schedule, Some("daily".to_string()));
    }
}

// Additional engine modules
pub mod atomic_upgrade;
pub mod sigmaupdatemanager;
pub mod update_manager;
