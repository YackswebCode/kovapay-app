use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Tokens persisted so the app can reopen straight into its PIN lock screen.
/// Stored in the app's private data directory with owner-only permissions.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct StoredSession {
    #[serde(default)]
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: String,
    #[serde(default)]
    pub api_base: String,
}

impl StoredSession {
    fn path(dir: &Path) -> PathBuf {
        dir.join("session.json")
    }

    pub fn save(&self, dir: &Path) -> io::Result<()> {
        if self.access_token.is_empty() || self.refresh_token.is_empty() {
            return Ok(());
        }
        fs::create_dir_all(dir)?;
        let path = Self::path(dir);
        let payload = serde_json::to_vec(self)?;
        write_private(&path, &payload)
    }

    pub fn load(dir: &Path) -> Option<Self> {
        let raw = fs::read(Self::path(dir)).ok()?;
        let session: StoredSession = serde_json::from_slice(&raw).ok()?;
        if session.access_token.is_empty() {
            None
        } else {
            Some(session)
        }
    }

    pub fn clear(dir: &Path) {
        let _ = fs::remove_file(Self::path(dir));
    }
}

/// Small device preferences that should survive a restart.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Preferences {
    #[serde(default)]
    pub last_email: String,
    #[serde(default)]
    pub hide_balance: bool,
    #[serde(default)]
    pub push_enabled: bool,
    /// Stable per-install id so the backend can tell this phone from another.
    #[serde(default)]
    pub device_id: String,
}

impl Preferences {
    fn path(dir: &Path) -> PathBuf {
        dir.join("preferences.json")
    }

    pub fn save(&self, dir: &Path) {
        if fs::create_dir_all(dir).is_err() {
            return;
        }
        if let Ok(payload) = serde_json::to_vec_pretty(self) {
            let _ = write_private(&Self::path(dir), &payload);
        }
    }

    pub fn load(dir: &Path) -> Self {
        let mut prefs: Preferences = fs::read(Self::path(dir))
            .ok()
            .and_then(|raw| serde_json::from_slice(&raw).ok())
            .unwrap_or_default();
        if prefs.device_id.trim().is_empty() {
            prefs.device_id = format!("and-{}", uuid::Uuid::new_v4());
            prefs.save(dir);
        }
        prefs
    }
}

/// The host passes the app's private directory; Android hands us the package
/// files dir via `KOVAPAY_DATA_DIR` (falling back to HOME, then temp).
pub fn data_dir() -> PathBuf {
    let base = std::env::var("KOVAPAY_DATA_DIR")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .filter(|v| !v.trim().is_empty())
                .map(PathBuf::from)
        })
        .unwrap_or_else(std::env::temp_dir);
    base.join(".kovapay")
}

fn write_private(path: &Path, payload: &[u8]) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::io::Write;
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(path)?;
        file.write_all(payload)?;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
        Ok(())
    }
    #[cfg(not(unix))]
    {
        fs::write(path, payload)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_roundtrip_and_clear() {
        let dir = std::env::temp_dir().join(format!("kovapay-test-{}", uuid::Uuid::new_v4()));
        let session = StoredSession {
            access_token: "access".into(),
            refresh_token: "refresh".into(),
            api_base: "http://localhost:8080".into(),
        };
        session.save(&dir).unwrap();
        assert_eq!(StoredSession::load(&dir).unwrap(), session);
        StoredSession::clear(&dir);
        assert!(StoredSession::load(&dir).is_none());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn empty_sessions_are_not_written() {
        let dir = std::env::temp_dir().join(format!("kovapay-test-{}", uuid::Uuid::new_v4()));
        StoredSession::default().save(&dir).unwrap();
        assert!(StoredSession::load(&dir).is_none());
    }

    #[test]
    fn preferences_roundtrip() {
        let dir = std::env::temp_dir().join(format!("kovapay-test-{}", uuid::Uuid::new_v4()));
        let prefs = Preferences {
            last_email: "ada@kovapay.online".into(),
            hide_balance: true,
            push_enabled: true,
            device_id: "and-test".into(),
        };
        prefs.save(&dir);
        assert_eq!(Preferences::load(&dir), prefs);
        let _ = fs::remove_dir_all(dir);
    }
}
