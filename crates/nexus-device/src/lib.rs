pub mod vms;

use chrono::{DateTime, Utc};
pub use vms::{CreateVmRecordRequest, VmRecord, VmRepository, VmStateUpdate};
use nexus_api::{Architecture, OsType};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Mutex;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum DeviceError {
    #[error("device '{0}' not found")]
    NotFound(String),

    #[error("invalid device configuration: {0}")]
    Validation(String),

    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceStatus {
    Created,
    Stopped,
    Starting,
    Running,
    Paused,
    Error,
}

impl std::fmt::Display for DeviceStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Created => write!(f, "created"),
            Self::Stopped => write!(f, "stopped"),
            Self::Starting => write!(f, "starting"),
            Self::Running => write!(f, "running"),
            Self::Paused => write!(f, "paused"),
            Self::Error => write!(f, "error"),
        }
    }
}

impl DeviceStatus {
    fn parse(s: &str) -> Self {
        match s {
            "stopped" => Self::Stopped,
            "starting" => Self::Starting,
            "running" => Self::Running,
            "paused" => Self::Paused,
            "error" => Self::Error,
            _ => Self::Created,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScreenProfile {
    pub width: u32,
    pub height: u32,
    pub dpi: u32,
    pub orientation: String,
}

impl ScreenProfile {
    pub fn default_for(os: OsType) -> Self {
        match os {
            OsType::Android => Self {
                width: 1080,
                height: 2400,
                dpi: 420,
                orientation: "portrait".to_string(),
            },
            OsType::IosSimulator => Self {
                width: 1179,
                height: 2556,
                dpi: 460,
                orientation: "portrait".to_string(),
            },
            OsType::KaiOs => Self {
                width: 240,
                height: 320,
                dpi: 160,
                orientation: "portrait".to_string(),
            },
            OsType::NexusOs => Self {
                width: 1080,
                height: 2340,
                dpi: 400,
                orientation: "portrait".to_string(),
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareConfig {
    pub vcpus: u32,
    pub ram_mb: u64,
    pub disk_gb: u32,
    pub screen: ScreenProfile,
    pub graphics_backend: String,
}

impl HardwareConfig {
    pub fn default_for(os: OsType) -> Self {
        let (vcpus, ram_mb, disk_gb) = match os {
            OsType::Android => (2, 2048, 8),
            OsType::NexusOs => (2, 1024, 4),
            OsType::KaiOs => (1, 512, 2),
            OsType::IosSimulator => (1, 512, 1),
        };
        Self {
            vcpus,
            ram_mb,
            disk_gb,
            screen: ScreenProfile::default_for(os),
            graphics_backend: "auto".to_string(),
        }
    }

    pub fn validate(&self) -> Result<(), DeviceError> {
        if self.vcpus == 0 || self.vcpus > 16 {
            return Err(DeviceError::Validation(format!(
                "vcpus must be between 1 and 16, got {}",
                self.vcpus
            )));
        }
        if self.ram_mb < 256 || self.ram_mb > 12_288 {
            return Err(DeviceError::Validation(format!(
                "ram_mb must be between 256 and 12288, got {}",
                self.ram_mb
            )));
        }
        if self.disk_gb == 0 || self.disk_gb > 256 {
            return Err(DeviceError::Validation(format!(
                "disk_gb must be between 1 and 256, got {}",
                self.disk_gb
            )));
        }
        if self.screen.width < 120 || self.screen.height < 120 {
            return Err(DeviceError::Validation(
                "screen dimensions must be at least 120x120".to_string(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateDeviceRequest {
    pub name: String,
    pub manufacturer: Option<String>,
    pub os_type: OsType,
    pub os_version: Option<String>,
    pub architecture: Option<Architecture>,
    pub vcpus: Option<u32>,
    pub ram_mb: Option<u64>,
    pub disk_gb: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceConfigPatch {
    pub name: Option<String>,
    pub vcpus: Option<u32>,
    pub ram_mb: Option<u64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub dpi: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceRecord {
    pub id: String,
    pub name: String,
    pub manufacturer: String,
    pub os_type: OsType,
    pub os_version: String,
    pub architecture: Architecture,
    pub hardware: HardwareConfig,
    pub storage_path: String,
    pub status: DeviceStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_boot_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityEntry {
    pub id: i64,
    pub device_id: Option<String>,
    pub action: String,
    pub detail: String,
    pub created_at: DateTime<Utc>,
}

pub struct DeviceRepository {
    conn: Mutex<Connection>,
}

impl DeviceRepository {
    pub fn open(db_path: &Path) -> Result<Self, DeviceError> {
        if let Some(parent) = db_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let conn = Connection::open(db_path)?;
        let repo = Self {
            conn: Mutex::new(conn),
        };
        repo.migrate()?;
        Ok(repo)
    }

    pub fn open_in_memory() -> Result<Self, DeviceError> {
        let conn = Connection::open_in_memory()?;
        let repo = Self {
            conn: Mutex::new(conn),
        };
        repo.migrate()?;
        Ok(repo)
    }

    fn migrate(&self) -> Result<(), DeviceError> {
        let conn = self.conn.lock().expect("device db mutex poisoned");
        conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS schema_migrations (
                version INTEGER PRIMARY KEY,
                applied_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS devices (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                manufacturer TEXT NOT NULL,
                os_type TEXT NOT NULL,
                os_version TEXT NOT NULL,
                architecture TEXT NOT NULL,
                hardware_json TEXT NOT NULL,
                storage_path TEXT NOT NULL,
                status TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                last_boot_at TEXT
            );

            CREATE TABLE IF NOT EXISTS activity_log (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                device_id TEXT,
                action TEXT NOT NULL,
                detail TEXT NOT NULL,
                created_at TEXT NOT NULL
            );
            "#,
        )?;

        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT OR IGNORE INTO schema_migrations (version, applied_at) VALUES (1, ?1)",
            params![now],
        )?;
        vms::VmRepository::migrate_connection(&conn)?;
        Ok(())
    }

    pub fn create(&self, req: &CreateDeviceRequest, storage_root: &Path) -> Result<DeviceRecord, DeviceError> {
        let name = req.name.trim();
        if name.is_empty() || name.len() > 80 {
            return Err(DeviceError::Validation(
                "device name must be between 1 and 80 characters".to_string(),
            ));
        }

        let mut hardware = HardwareConfig::default_for(req.os_type);
        if let Some(vcpus) = req.vcpus {
            hardware.vcpus = vcpus;
        }
        if let Some(ram_mb) = req.ram_mb {
            hardware.ram_mb = ram_mb;
        }
        if let Some(disk_gb) = req.disk_gb {
            hardware.disk_gb = disk_gb;
        }
        hardware.validate()?;

        let id = format!("nx-{}", &Uuid::new_v4().simple().to_string()[..10]);
        let manufacturer = req
            .manufacturer
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "NEXUS Virtual".to_string());
        let os_version = req
            .os_version
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| default_os_version(req.os_type).to_string());
        let architecture = req
            .architecture
            .unwrap_or_else(|| req.os_type.default_architecture());
        let storage_path = storage_root.join(&id).display().to_string();
        let now = Utc::now();
        let record = DeviceRecord {
            id: id.clone(),
            name: name.to_string(),
            manufacturer,
            os_type: req.os_type,
            os_version,
            architecture,
            hardware,
            storage_path,
            status: DeviceStatus::Created,
            created_at: now,
            updated_at: now,
            last_boot_at: None,
        };

        let hw_json = serde_json::to_string(&record.hardware)?;
        let conn = self.conn.lock().expect("device db mutex poisoned");
        conn.execute(
            r#"
            INSERT INTO devices (
                id, name, manufacturer, os_type, os_version, architecture,
                hardware_json, storage_path, status, created_at, updated_at, last_boot_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, NULL)
            "#,
            params![
                record.id,
                record.name,
                record.manufacturer,
                record.os_type.to_string(),
                record.os_version,
                record.architecture.to_string(),
                hw_json,
                record.storage_path,
                record.status.to_string(),
                record.created_at.to_rfc3339(),
                record.updated_at.to_rfc3339(),
            ],
        )?;
        conn.execute(
            "INSERT INTO activity_log (device_id, action, detail, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![
                record.id,
                "device.create",
                format!("Created {} device '{}' ({}, {} MB RAM, {} vCPU)", record.os_type, record.name, record.architecture, record.hardware.ram_mb, record.hardware.vcpus),
                now.to_rfc3339(),
            ],
        )?;

        Ok(record)
    }

    pub fn list(&self) -> Result<Vec<DeviceRecord>, DeviceError> {
        let conn = self.conn.lock().expect("device db mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT id, name, manufacturer, os_type, os_version, architecture, hardware_json, storage_path, status, created_at, updated_at, last_boot_at FROM devices ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map([], map_device_row)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn get(&self, id: &str) -> Result<DeviceRecord, DeviceError> {
        let conn = self.conn.lock().expect("device db mutex poisoned");
        conn.query_row(
            "SELECT id, name, manufacturer, os_type, os_version, architecture, hardware_json, storage_path, status, created_at, updated_at, last_boot_at FROM devices WHERE id = ?1",
            params![id],
            map_device_row,
        )
        .optional()?
        .ok_or_else(|| DeviceError::NotFound(id.to_string()))
    }

    pub fn configure(&self, id: &str, patch: &DeviceConfigPatch) -> Result<DeviceRecord, DeviceError> {
        let mut dev = self.get(id)?;
        if let Some(name) = &patch.name {
            let trimmed = name.trim();
            if trimmed.is_empty() || trimmed.len() > 80 {
                return Err(DeviceError::Validation(
                    "device name must be between 1 and 80 characters".to_string(),
                ));
            }
            dev.name = trimmed.to_string();
        }
        if let Some(vcpus) = patch.vcpus {
            dev.hardware.vcpus = vcpus;
        }
        if let Some(ram_mb) = patch.ram_mb {
            dev.hardware.ram_mb = ram_mb;
        }
        if let Some(w) = patch.width {
            dev.hardware.screen.width = w;
        }
        if let Some(h) = patch.height {
            dev.hardware.screen.height = h;
        }
        if let Some(dpi) = patch.dpi {
            dev.hardware.screen.dpi = dpi;
        }
        dev.hardware.validate()?;
        dev.updated_at = Utc::now();

        let hw_json = serde_json::to_string(&dev.hardware)?;
        let conn = self.conn.lock().expect("device db mutex poisoned");
        conn.execute(
            "UPDATE devices SET name = ?1, hardware_json = ?2, updated_at = ?3 WHERE id = ?4",
            params![dev.name, hw_json, dev.updated_at.to_rfc3339(), dev.id],
        )?;
        conn.execute(
            "INSERT INTO activity_log (device_id, action, detail, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![
                dev.id,
                "device.configure",
                format!("Updated configuration ({} MB RAM, {} vCPU, {}x{})", dev.hardware.ram_mb, dev.hardware.vcpus, dev.hardware.screen.width, dev.hardware.screen.height),
                dev.updated_at.to_rfc3339(),
            ],
        )?;
        Ok(dev)
    }

    pub fn delete(&self, id: &str) -> Result<DeviceRecord, DeviceError> {
        let dev = self.get(id)?;
        let conn = self.conn.lock().expect("device db mutex poisoned");
        conn.execute("DELETE FROM devices WHERE id = ?1", params![id])?;
        conn.execute(
            "INSERT INTO activity_log (device_id, action, detail, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![
                id,
                "device.delete",
                format!("Deleted device metadata for '{}'", dev.name),
                Utc::now().to_rfc3339(),
            ],
        )?;
        Ok(dev)
    }

    pub fn recent_activity(&self, device_id: Option<&str>, limit: usize) -> Result<Vec<ActivityEntry>, DeviceError> {
        let conn = self.conn.lock().expect("device db mutex poisoned");
        let limit = limit.clamp(1, 200) as i64;
        let mut out = Vec::new();
        if let Some(id) = device_id {
            let mut stmt = conn.prepare(
                "SELECT id, device_id, action, detail, created_at FROM activity_log WHERE device_id = ?1 ORDER BY id DESC LIMIT ?2",
            )?;
            let rows = stmt.query_map(params![id, limit], map_activity_row)?;
            for r in rows {
                out.push(r?);
            }
        } else {
            let mut stmt = conn.prepare(
                "SELECT id, device_id, action, detail, created_at FROM activity_log ORDER BY id DESC LIMIT ?1",
            )?;
            let rows = stmt.query_map(params![limit], map_activity_row)?;
            for r in rows {
                out.push(r?);
            }
        }
        Ok(out)
    }
}

fn default_os_version(os: OsType) -> &'static str {
    match os {
        OsType::Android => "14 (API 34)",
        OsType::IosSimulator => "iOS UI Preview 1",
        OsType::KaiOs => "3.1 (dev-sim)",
        OsType::NexusOs => "0.1.0-alpha (Linux ARM64)",
    }
}

fn map_device_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<DeviceRecord> {
    let os_raw: String = row.get(3)?;
    let arch_raw: String = row.get(5)?;
    let hw_raw: String = row.get(6)?;
    let status_raw: String = row.get(8)?;
    let created_raw: String = row.get(9)?;
    let updated_raw: String = row.get(10)?;
    let last_boot_raw: Option<String> = row.get(11)?;

    let os_type = os_raw.parse::<OsType>().unwrap_or(OsType::NexusOs);
    let architecture = arch_raw.parse::<Architecture>().unwrap_or(Architecture::Arm64);
    let hardware: HardwareConfig = serde_json::from_str(&hw_raw)
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(6, rusqlite::types::Type::Text, Box::new(e)))?;
    let created_at = DateTime::parse_from_rfc3339(&created_raw)
        .map(|d| d.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now());
    let updated_at = DateTime::parse_from_rfc3339(&updated_raw)
        .map(|d| d.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now());
    let last_boot_at = last_boot_raw
        .and_then(|s| DateTime::parse_from_rfc3339(&s).ok())
        .map(|d| d.with_timezone(&Utc));

    Ok(DeviceRecord {
        id: row.get(0)?,
        name: row.get(1)?,
        manufacturer: row.get(2)?,
        os_type,
        os_version: row.get(4)?,
        architecture,
        hardware,
        storage_path: row.get(7)?,
        status: DeviceStatus::parse(&status_raw),
        created_at,
        updated_at,
        last_boot_at,
    })
}

fn map_activity_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ActivityEntry> {
    let ts: String = row.get(4)?;
    Ok(ActivityEntry {
        id: row.get(0)?,
        device_id: row.get(1)?,
        action: row.get(2)?,
        detail: row.get(3)?,
        created_at: DateTime::parse_from_rfc3339(&ts)
            .map(|d| d.with_timezone(&Utc))
            .unwrap_or_else(|_| Utc::now()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crud_roundtrip_persists_to_sqlite() {
        let tmp = tempfile::tempdir().unwrap();
        let db = tmp.path().join("nexus.db");
        let repo = DeviceRepository::open(&db).unwrap();

        let created = repo
            .create(
                &CreateDeviceRequest {
                    name: "Pixel Lab".to_string(),
                    manufacturer: None,
                    os_type: OsType::Android,
                    os_version: None,
                    architecture: None,
                    vcpus: Some(2),
                    ram_mb: Some(2048),
                    disk_gb: Some(8),
                },
                tmp.path(),
            )
            .unwrap();

        let fetched = repo.get(&created.id).unwrap();
        assert_eq!(fetched.name, "Pixel Lab");
        assert_eq!(fetched.os_type, OsType::Android);
        assert_eq!(fetched.hardware.ram_mb, 2048);

        let updated = repo
            .configure(
                &created.id,
                &DeviceConfigPatch {
                    name: Some("Pixel Lab 2".to_string()),
                    vcpus: Some(3),
                    ram_mb: Some(3072),
                    width: None,
                    height: None,
                    dpi: None,
                },
            )
            .unwrap();
        assert_eq!(updated.name, "Pixel Lab 2");
        assert_eq!(updated.hardware.vcpus, 3);

        let logs = repo.recent_activity(Some(&created.id), 10).unwrap();
        assert_eq!(logs.len(), 2);

        repo.delete(&created.id).unwrap();
        assert!(repo.get(&created.id).is_err());
    }

    #[test]
    fn rejects_excessive_or_empty_configuration() {
        let repo = DeviceRepository::open_in_memory().unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let bad = CreateDeviceRequest {
            name: "   ".to_string(),
            manufacturer: None,
            os_type: OsType::NexusOs,
            os_version: None,
            architecture: None,
            vcpus: None,
            ram_mb: None,
            disk_gb: None,
        };
        assert!(repo.create(&bad, tmp.path()).is_err());

        let too_much_ram = CreateDeviceRequest {
            name: "Huge".to_string(),
            manufacturer: None,
            os_type: OsType::Android,
            os_version: None,
            architecture: None,
            vcpus: Some(2),
            ram_mb: Some(65536),
            disk_gb: Some(8),
        };
        assert!(repo.create(&too_much_ram, tmp.path()).is_err());
    }
}
