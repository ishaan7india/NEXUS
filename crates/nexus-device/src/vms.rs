use crate::DeviceError;
use chrono::{DateTime, Utc};
use nexus_api::{AccelerationType, Architecture};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Mutex;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmRecord {
    pub id: String,
    pub name: String,
    pub architecture: Architecture,
    pub machine_type: String,
    pub cpu_model: String,
    pub vcpus: u32,
    pub ram_mb: u64,
    pub disk_gb: u32,
    pub disk_path: Option<String>,
    pub iso_path: Option<String>,
    pub kernel_path: Option<String>,
    pub initrd_path: Option<String>,
    pub cmdline: Option<String>,
    pub acceleration: AccelerationType,
    pub display_backend: String,
    pub enable_serial_console: bool,
    pub enable_user_network: bool,
    pub serial_log_path: Option<String>,
    pub state: String,
    pub pid: Option<u32>,
    pub qmp_port: Option<u16>,
    pub boot_evidence: Option<String>,
    pub last_exit_code: Option<i32>,
    pub last_error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_boot_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateVmRecordRequest {
    pub name: String,
    pub architecture: Architecture,
    pub machine_type: String,
    pub cpu_model: String,
    pub vcpus: u32,
    pub ram_mb: u64,
    pub disk_gb: u32,
    pub disk_path: Option<String>,
    pub iso_path: Option<String>,
    pub kernel_path: Option<String>,
    pub initrd_path: Option<String>,
    pub cmdline: Option<String>,
    pub acceleration: AccelerationType,
    pub display_backend: String,
    pub enable_serial_console: bool,
    pub enable_user_network: bool,
    pub serial_log_path: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct VmStateUpdate {
    pub state: String,
    pub pid: Option<u32>,
    pub qmp_port: Option<u16>,
    pub boot_evidence: Option<String>,
    pub last_exit_code: Option<i32>,
    pub last_error: Option<String>,
    pub last_boot_at: Option<DateTime<Utc>>,
}

pub struct VmRepository {
    conn: Mutex<Connection>,
}

impl VmRepository {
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

    pub fn migrate_connection(conn: &Connection) -> Result<(), DeviceError> {
        conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS schema_migrations (
                version INTEGER PRIMARY KEY,
                applied_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS vms (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                architecture TEXT NOT NULL,
                machine_type TEXT NOT NULL,
                cpu_model TEXT NOT NULL,
                vcpus INTEGER NOT NULL,
                ram_mb INTEGER NOT NULL,
                disk_gb INTEGER NOT NULL,
                disk_path TEXT,
                kernel_path TEXT,
                initrd_path TEXT,
                cmdline TEXT,
                acceleration TEXT NOT NULL,
                display_backend TEXT NOT NULL,
                enable_serial_console INTEGER NOT NULL,
                enable_user_network INTEGER NOT NULL,
                serial_log_path TEXT,
                state TEXT NOT NULL,
                pid INTEGER,
                qmp_port INTEGER,
                boot_evidence TEXT,
                last_exit_code INTEGER,
                last_error TEXT,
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
        let has_iso_col: bool = conn
            .prepare("PRAGMA table_info(vms)")?
            .query_map([], |r| r.get::<_, String>(1))?
            .filter_map(Result::ok)
            .any(|name| name == "iso_path");
        if !has_iso_col {
            conn.execute("ALTER TABLE vms ADD COLUMN iso_path TEXT", [])?;
        }
        let has_runtime_col: bool = conn
            .prepare("PRAGMA table_info(vms)")?
            .query_map([], |r| r.get::<_, String>(1))?
            .filter_map(Result::ok)
            .any(|name| name == "runtime_type");
        if !has_runtime_col {
            conn.execute(
                "ALTER TABLE vms ADD COLUMN runtime_type TEXT NOT NULL DEFAULT 'qemu'",
                [],
            )?;
        }
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT OR IGNORE INTO schema_migrations (version, applied_at) VALUES (2, ?1)",
            params![now],
        )?;
        conn.execute(
            "INSERT OR IGNORE INTO schema_migrations (version, applied_at) VALUES (3, ?1)",
            params![now],
        )?;
        conn.execute(
            "INSERT OR IGNORE INTO schema_migrations (version, applied_at) VALUES (4, ?1)",
            params![now],
        )?;
        Ok(())
    }

    fn migrate(&self) -> Result<(), DeviceError> {
        let conn = self.conn.lock().expect("vm db mutex poisoned");
        Self::migrate_connection(&conn)
    }

    pub fn create(&self, req: &CreateVmRecordRequest) -> Result<VmRecord, DeviceError> {
        let name = req.name.trim();
        if name.is_empty() || name.len() > 80 {
            return Err(DeviceError::Validation(
                "VM name must be between 1 and 80 characters".to_string(),
            ));
        }
        let id = format!("vm-{}", &Uuid::new_v4().simple().to_string()[..10]);
        let now = Utc::now();

        let rec = VmRecord {
            id: id.clone(),
            name: name.to_string(),
            architecture: req.architecture,
            machine_type: req.machine_type.clone(),
            cpu_model: req.cpu_model.clone(),
            vcpus: req.vcpus,
            ram_mb: req.ram_mb,
            disk_gb: req.disk_gb,
            disk_path: req.disk_path.clone(),
            iso_path: req.iso_path.clone(),
            kernel_path: req.kernel_path.clone(),
            initrd_path: req.initrd_path.clone(),
            cmdline: req.cmdline.clone(),
            acceleration: req.acceleration,
            display_backend: req.display_backend.clone(),
            enable_serial_console: req.enable_serial_console,
            enable_user_network: req.enable_user_network,
            serial_log_path: req.serial_log_path.clone(),
            state: "created".to_string(),
            pid: None,
            qmp_port: None,
            boot_evidence: None,
            last_exit_code: None,
            last_error: None,
            created_at: now,
            updated_at: now,
            last_boot_at: None,
        };

        let conn = self.conn.lock().expect("vm db mutex poisoned");
        conn.execute(
            r#"
            INSERT INTO vms (
                id, name, architecture, machine_type, cpu_model, vcpus, ram_mb, disk_gb,
                disk_path, kernel_path, initrd_path, cmdline, acceleration, display_backend,
                enable_serial_console, enable_user_network, serial_log_path,
                state, pid, qmp_port, boot_evidence, last_exit_code, last_error,
                created_at, updated_at, last_boot_at, iso_path
            ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8,
                ?9, ?10, ?11, ?12, ?13, ?14,
                ?15, ?16, ?17,
                ?18, NULL, NULL, NULL, NULL, NULL,
                ?19, ?20, NULL, ?21
            )
            "#,
            params![
                rec.id,
                rec.name,
                rec.architecture.to_string(),
                rec.machine_type,
                rec.cpu_model,
                rec.vcpus as i64,
                rec.ram_mb as i64,
                rec.disk_gb as i64,
                rec.disk_path,
                rec.kernel_path,
                rec.initrd_path,
                rec.cmdline,
                rec.acceleration.to_string(),
                rec.display_backend,
                i32::from(rec.enable_serial_console),
                i32::from(rec.enable_user_network),
                rec.serial_log_path,
                rec.state,
                rec.created_at.to_rfc3339(),
                rec.updated_at.to_rfc3339(),
                rec.iso_path,
            ],
        )?;
        conn.execute(
            "INSERT INTO activity_log (device_id, action, detail, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![
                rec.id,
                "vm.create",
                format!(
                    "Created {} VM '{}' ({}, {} MB RAM, {} vCPU, {} GB disk)",
                    rec.architecture, rec.name, rec.machine_type, rec.ram_mb, rec.vcpus, rec.disk_gb
                ),
                now.to_rfc3339(),
            ],
        )?;

        Ok(rec)
    }

    pub fn list(&self) -> Result<Vec<VmRecord>, DeviceError> {
        let conn = self.conn.lock().expect("vm db mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT id, name, architecture, machine_type, cpu_model, vcpus, ram_mb, disk_gb,
                    disk_path, kernel_path, initrd_path, cmdline, acceleration, display_backend,
                    enable_serial_console, enable_user_network, serial_log_path,
                    state, pid, qmp_port, boot_evidence, last_exit_code, last_error,
                    created_at, updated_at, last_boot_at, iso_path
             FROM vms ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map([], map_vm_row)?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn get(&self, id: &str) -> Result<VmRecord, DeviceError> {
        let conn = self.conn.lock().expect("vm db mutex poisoned");
        conn.query_row(
            "SELECT id, name, architecture, machine_type, cpu_model, vcpus, ram_mb, disk_gb,
                    disk_path, kernel_path, initrd_path, cmdline, acceleration, display_backend,
                    enable_serial_console, enable_user_network, serial_log_path,
                    state, pid, qmp_port, boot_evidence, last_exit_code, last_error,
                    created_at, updated_at, last_boot_at, iso_path
             FROM vms WHERE id = ?1",
            params![id],
            map_vm_row,
        )
        .optional()?
        .ok_or_else(|| DeviceError::NotFound(id.to_string()))
    }

    pub fn update_state(&self, id: &str, upd: &VmStateUpdate) -> Result<VmRecord, DeviceError> {
        let now = Utc::now();
        let conn = self.conn.lock().expect("vm db mutex poisoned");
        let updated = conn.execute(
            "UPDATE vms SET state = ?1, pid = ?2, qmp_port = ?3, boot_evidence = ?4,
                            last_exit_code = ?5, last_error = ?6,
                            last_boot_at = COALESCE(?7, last_boot_at), updated_at = ?8
             WHERE id = ?9",
            params![
                upd.state,
                upd.pid.map(i64::from),
                upd.qmp_port.map(i64::from),
                upd.boot_evidence,
                upd.last_exit_code,
                upd.last_error,
                upd.last_boot_at.map(|t| t.to_rfc3339()),
                now.to_rfc3339(),
                id,
            ],
        )?;
        if updated == 0 {
            return Err(DeviceError::NotFound(id.to_string()));
        }
        drop(conn);
        self.get(id)
    }

    pub fn set_serial_log_path(&self, id: &str, log_path: &str) -> Result<(), DeviceError> {
        let conn = self.conn.lock().expect("vm db mutex poisoned");
        conn.execute(
            "UPDATE vms SET serial_log_path = ?1, updated_at = ?2 WHERE id = ?3",
            params![log_path, Utc::now().to_rfc3339(), id],
        )?;
        Ok(())
    }

    pub fn set_disk_path(&self, id: &str, disk_path: &str) -> Result<(), DeviceError> {
        let conn = self.conn.lock().expect("vm db mutex poisoned");
        conn.execute(
            "UPDATE vms SET disk_path = ?1, updated_at = ?2 WHERE id = ?3",
            params![disk_path, Utc::now().to_rfc3339(), id],
        )?;
        Ok(())
    }

    pub fn set_display_backend(&self, id: &str, backend: &str) -> Result<(), DeviceError> {
        let conn = self.conn.lock().expect("vm db mutex poisoned");
        conn.execute(
            "UPDATE vms SET display_backend = ?1, updated_at = ?2 WHERE id = ?3",
            params![backend, Utc::now().to_rfc3339(), id],
        )?;
        Ok(())
    }

    pub fn log_event(&self, id: &str, action: &str, detail: &str) -> Result<(), DeviceError> {
        let conn = self.conn.lock().expect("vm db mutex poisoned");
        conn.execute(
            "INSERT INTO activity_log (device_id, action, detail, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![id, action, detail, Utc::now().to_rfc3339()],
        )?;
        Ok(())
    }

    pub fn delete(&self, id: &str) -> Result<VmRecord, DeviceError> {
        let rec = self.get(id)?;
        let conn = self.conn.lock().expect("vm db mutex poisoned");
        conn.execute("DELETE FROM vms WHERE id = ?1", params![id])?;
        conn.execute(
            "INSERT INTO activity_log (device_id, action, detail, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![
                id,
                "vm.delete",
                format!("Deleted VM metadata for '{}'", rec.name),
                Utc::now().to_rfc3339(),
            ],
        )?;
        Ok(rec)
    }
}

fn parse_accel(s: &str) -> AccelerationType {
    match s.trim().to_ascii_lowercase().as_str() {
        "whpx" => AccelerationType::Whpx,
        "hyper-v" | "hyperv" => AccelerationType::HyperV,
        "kvm" => AccelerationType::Kvm,
        "hvf" => AccelerationType::Hvf,
        "tcg" => AccelerationType::Tcg,
        _ => AccelerationType::None,
    }
}

fn parse_ts(s: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(s)
        .map(|d| d.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now())
}

fn map_vm_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<VmRecord> {
    let arch_raw: String = row.get(2)?;
    let accel_raw: String = row.get(12)?;
    let created_raw: String = row.get(23)?;
    let updated_raw: String = row.get(24)?;
    let last_boot_raw: Option<String> = row.get(25)?;
    let serial_int: i32 = row.get(14)?;
    let net_int: i32 = row.get(15)?;
    let pid_opt: Option<i64> = row.get(18)?;
    let qmp_opt: Option<i64> = row.get(19)?;

    Ok(VmRecord {
        id: row.get(0)?,
        name: row.get(1)?,
        architecture: arch_raw.parse::<Architecture>().unwrap_or(Architecture::Arm64),
        machine_type: row.get(3)?,
        cpu_model: row.get(4)?,
        vcpus: row.get::<_, i64>(5)? as u32,
        ram_mb: row.get::<_, i64>(6)? as u64,
        disk_gb: row.get::<_, i64>(7)? as u32,
        disk_path: row.get(8)?,
        iso_path: row.get(26)?,
        kernel_path: row.get(9)?,
        initrd_path: row.get(10)?,
        cmdline: row.get(11)?,
        acceleration: parse_accel(&accel_raw),
        display_backend: row.get(13)?,
        enable_serial_console: serial_int != 0,
        enable_user_network: net_int != 0,
        serial_log_path: row.get(16)?,
        state: row.get(17)?,
        pid: pid_opt.and_then(|v| u32::try_from(v).ok()),
        qmp_port: qmp_opt.and_then(|v| u16::try_from(v).ok()),
        boot_evidence: row.get(20)?,
        last_exit_code: row.get(21)?,
        last_error: row.get(22)?,
        created_at: parse_ts(&created_raw),
        updated_at: parse_ts(&updated_raw),
        last_boot_at: last_boot_raw.map(|s| parse_ts(&s)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CreateDeviceRequest, DeviceRepository};
    use nexus_api::OsType;

    #[test]
    fn v2_migration_preserves_existing_devices_and_persists_vms() {
        let tmp = tempfile::tempdir().unwrap();
        let db_path = tmp.path().join("nexus.db");

        // Create v1 device record first
        let dev_repo = DeviceRepository::open(&db_path).unwrap();
        let dev = dev_repo
            .create(
                &CreateDeviceRequest {
                    name: "Existing Device".to_string(),
                    manufacturer: None,
                    os_type: OsType::NexusOs,
                    os_version: None,
                    architecture: None,
                    vcpus: Some(2),
                    ram_mb: Some(1024),
                    disk_gb: Some(4),
                },
                tmp.path(),
            )
            .unwrap();

        // Open VM repo on same DB (runs migration v2)
        let vm_repo = VmRepository::open(&db_path).unwrap();
        let vm = vm_repo
            .create(&CreateVmRecordRequest {
                name: "NEXUS ARM64".to_string(),
                architecture: Architecture::Arm64,
                machine_type: "virt".to_string(),
                cpu_model: "cortex-a57".to_string(),
                vcpus: 2,
                ram_mb: 512,
                disk_gb: 4,
                disk_path: None,
                iso_path: None,
                kernel_path: None,
                initrd_path: None,
                cmdline: Some("console=ttyAMA0".to_string()),
                acceleration: AccelerationType::Tcg,
                display_backend: "none".to_string(),
                enable_serial_console: true,
                enable_user_network: true,
                serial_log_path: None,
            })
            .unwrap();

        assert_eq!(dev_repo.get(&dev.id).unwrap().name, "Existing Device");
        assert_eq!(vm_repo.get(&vm.id).unwrap().ram_mb, 512);
        assert_eq!(vm_repo.get(&vm.id).unwrap().state, "created");

        let updated = vm_repo
            .update_state(
                &vm.id,
                &VmStateUpdate {
                    state: "booted".to_string(),
                    pid: Some(4242),
                    qmp_port: Some(4444),
                    boot_evidence: Some("Welcome to Alpine".to_string()),
                    last_boot_at: Some(Utc::now()),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(updated.state, "booted");
        assert_eq!(updated.pid, Some(4242));

        vm_repo.delete(&vm.id).unwrap();
        assert!(vm_repo.get(&vm.id).is_err());
    }
}
