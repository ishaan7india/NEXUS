use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NexusOsArtifact {
    pub file: String,
    pub size_bytes: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NexusOsManifest {
    pub schema_version: u32,
    pub os_id: String,
    pub os_name: String,
    pub version: String,
    pub codename: String,
    pub milestone: String,
    #[serde(default)]
    pub build_profile: Option<String>,
    #[serde(default)]
    pub root_auth: Option<String>,
    #[serde(default)]
    pub non_root_user: Option<String>,
    #[serde(default)]
    pub ssh_enabled: Option<bool>,
    pub architecture: String,
    pub machine_type: String,
    pub cpu_model: String,
    pub kernel_version: String,
    pub buildroot_version: String,
    pub buildroot_branch: String,
    pub init_system: String,
    pub libc: String,
    pub rootfs_format: String,
    pub rootfs_label: String,
    #[serde(default)]
    pub persistent_log_dir: Option<String>,
    #[serde(default)]
    pub services: Option<Vec<String>>,
    pub recommended_ram_mb: u64,
    pub recommended_vcpus: u32,
    pub recommended_cmdline: String,
    pub boot_markers: Vec<String>,
    pub built_at_utc: String,
    pub artifacts: BTreeMap<String, NexusOsArtifact>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvalidNexusOsRelease {
    pub dir_name: String,
    pub path: PathBuf,
    pub error: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NexusOsDiscoveryReport {
    pub images: Vec<DiscoveredNexusOsImage>,
    pub invalid_releases: Vec<InvalidNexusOsRelease>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredNexusOsImage {
    pub manifest_path: PathBuf,
    pub image_dir: PathBuf,
    pub kernel_path: PathBuf,
    pub rootfs_path: PathBuf,
    pub manifest: NexusOsManifest,
    pub files_present: bool,
    pub checksums_checked: bool,
    pub verified: bool,
    pub verification_error: Option<String>,
}

fn is_safe_filename(name: &str) -> bool {
    !name.trim().is_empty()
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains("..")
        && !name.contains(',')
}

fn is_valid_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn validate_manifest(m: &NexusOsManifest) -> Result<(), String> {
    if m.schema_version != 1 {
        return Err(format!(
            "unsupported manifest schema_version {} (expected 1)",
            m.schema_version
        ));
    }
    for (field, val) in [
        ("os_id", m.os_id.as_str()),
        ("os_name", m.os_name.as_str()),
        ("version", m.version.as_str()),
        ("architecture", m.architecture.as_str()),
        ("machine_type", m.machine_type.as_str()),
        ("cpu_model", m.cpu_model.as_str()),
        ("recommended_cmdline", m.recommended_cmdline.as_str()),
    ] {
        if val.trim().is_empty() {
            return Err(format!("manifest field '{field}' must not be empty"));
        }
    }
    if m.recommended_ram_mb < 128 || m.recommended_vcpus == 0 {
        return Err("manifest recommended_ram_mb/recommended_vcpus out of bounds".to_string());
    }
    if m.boot_markers.is_empty() || m.boot_markers.iter().all(|s| s.trim().is_empty()) {
        return Err("manifest must specify at least one non-empty boot marker".to_string());
    }
    for key in ["kernel", "rootfs"] {
        let art = m
            .artifacts
            .get(key)
            .ok_or_else(|| format!("manifest missing required artifact '{key}'"))?;
        if !is_safe_filename(&art.file) {
            return Err(format!(
                "manifest artifact '{key}' has unsafe filename '{}'",
                art.file
            ));
        }
        if art.size_bytes == 0 {
            return Err(format!("manifest artifact '{key}' has zero size_bytes"));
        }
        if !is_valid_sha256_hex(&art.sha256) {
            return Err(format!(
                "manifest artifact '{key}' has invalid sha256 '{}'",
                art.sha256
            ));
        }
    }
    Ok(())
}

pub fn load_and_inspect_manifest(
    manifest_path: &Path,
    verify_checksums: bool,
) -> Result<DiscoveredNexusOsImage, String> {
    let raw = std::fs::read_to_string(manifest_path)
        .map_err(|e| format!("failed to read '{}': {e}", manifest_path.display()))?;
    let manifest: NexusOsManifest = serde_json::from_str(&raw)
        .map_err(|e| format!("failed to parse '{}': {e}", manifest_path.display()))?;
    validate_manifest(&manifest)?;

    let image_dir = manifest_path
        .parent()
        .ok_or_else(|| format!("manifest '{}' has no parent directory", manifest_path.display()))?
        .to_path_buf();
    let kernel_art = &manifest.artifacts["kernel"];
    let rootfs_art = &manifest.artifacts["rootfs"];
    let kernel_path = image_dir.join(&kernel_art.file);
    let rootfs_path = image_dir.join(&rootfs_art.file);

    let files_present = kernel_path.is_file() && rootfs_path.is_file();
    if !files_present {
        return Ok(DiscoveredNexusOsImage {
            manifest_path: manifest_path.to_path_buf(),
            image_dir,
            kernel_path,
            rootfs_path,
            manifest,
            files_present: false,
            checksums_checked: false,
            verified: false,
            verification_error: Some("One or more referenced image artifacts are missing.".to_string()),
        });
    }

    if !verify_checksums {
        let size_ok = std::fs::metadata(&kernel_path).map(|m| m.len()).ok() == Some(kernel_art.size_bytes)
            && std::fs::metadata(&rootfs_path).map(|m| m.len()).ok() == Some(rootfs_art.size_bytes);
        return Ok(DiscoveredNexusOsImage {
            manifest_path: manifest_path.to_path_buf(),
            image_dir,
            kernel_path,
            rootfs_path,
            manifest,
            files_present: true,
            checksums_checked: false,
            verified: size_ok,
            verification_error: (!size_ok)
                .then(|| "Artifact byte size does not match manifest.".to_string()),
        });
    }

    let mut error = None;
    for (label, path, art) in [
        ("kernel", &kernel_path, kernel_art),
        ("rootfs", &rootfs_path, rootfs_art),
    ] {
        let actual_size = std::fs::metadata(path)
            .map_err(|e| format!("stat '{label}' failed: {e}"))?
            .len();
        if actual_size != art.size_bytes {
            error = Some(format!(
                "{label} size mismatch: expected {} bytes, got {actual_size}",
                art.size_bytes
            ));
            break;
        }
        let actual_sha = sha256_file(path)
            .map_err(|e| format!("SHA-256 '{label}' failed: {e}"))?;
        if !actual_sha.eq_ignore_ascii_case(&art.sha256) {
            error = Some(format!(
                "{label} SHA-256 mismatch: expected {}, got {actual_sha}",
                art.sha256
            ));
            break;
        }
    }

    Ok(DiscoveredNexusOsImage {
        manifest_path: manifest_path.to_path_buf(),
        image_dir,
        kernel_path,
        rootfs_path,
        manifest,
        files_present: true,
        checksums_checked: true,
        verified: error.is_none(),
        verification_error: error,
    })
}

/// Scans `<images_dir>/nexus-os/*/` and returns both valid releases and any invalid release directories.
/// Loose files directly inside `<images_dir>/nexus-os/` are ignored and never treated as OS images.
pub fn discover_nexus_os_images_detailed(
    images_dir: &Path,
    verify_checksums: bool,
) -> NexusOsDiscoveryReport {
    let root = images_dir.join("nexus-os");
    let Ok(entries) = std::fs::read_dir(root) else {
        return NexusOsDiscoveryReport {
            images: Vec::new(),
            invalid_releases: Vec::new(),
        };
    };
    let mut images = Vec::new();
    let mut invalid_releases = Vec::new();
    for entry in entries.flatten() {
        let dir_path = entry.path();
        if !dir_path.is_dir() {
            continue;
        }
        let dir_name = entry.file_name().to_string_lossy().to_string();
        let manifest_path = dir_path.join("manifest.json");
        if !manifest_path.is_file() {
            invalid_releases.push(InvalidNexusOsRelease {
                dir_name,
                path: dir_path,
                error: "Missing manifest.json in release directory.".to_string(),
            });
            continue;
        }
        match load_and_inspect_manifest(&manifest_path, verify_checksums) {
            Ok(img) => images.push(img),
            Err(error) => invalid_releases.push(InvalidNexusOsRelease {
                dir_name,
                path: dir_path,
                error,
            }),
        }
    }
    images.sort_by(|a, b| a.manifest.version.cmp(&b.manifest.version));
    invalid_releases.sort_by(|a, b| a.dir_name.cmp(&b.dir_name));
    NexusOsDiscoveryReport {
        images,
        invalid_releases,
    }
}

/// Scans `<images_dir>/nexus-os/*/manifest.json` and returns valid discovered images sorted by version.
pub fn discover_nexus_os_images(
    images_dir: &Path,
    verify_checksums: bool,
) -> Vec<DiscoveredNexusOsImage> {
    discover_nexus_os_images_detailed(images_dir, verify_checksums).images
}

/// Streaming SHA-256: uses Windows CNG (`bcrypt.dll`) on Windows for ~500× faster debug-build
/// hashing (~0.2s per 256 MB vs ~2–3 min), and pure-Rust FIPS 180-4 elsewhere.
pub fn sha256_file(path: &Path) -> std::io::Result<String> {
    #[cfg(windows)]
    {
        if let Ok(hex) = sha256_file_cng(path) {
            return Ok(hex);
        }
    }
    sha256_file_pure_rust(path)
}

/// Streaming pure-Rust FIPS 180-4 SHA-256 (portable fallback & cross-check reference).
pub fn sha256_file_pure_rust(path: &Path) -> std::io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher.finalize_hex())
}

#[cfg(windows)]
fn sha256_file_cng(path: &Path) -> std::io::Result<String> {
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};

    type NtStatus = i32;
    type AlgHandle = *mut c_void;
    type HashHandle = *mut c_void;

    #[link(name = "bcrypt")]
    extern "system" {
        fn BCryptOpenAlgorithmProvider(
            ph_algorithm: *mut AlgHandle,
            psz_alg_id: *const u16,
            psz_implementation: *const u16,
            dw_flags: u32,
        ) -> NtStatus;
        fn BCryptCloseAlgorithmProvider(h_algorithm: AlgHandle, dw_flags: u32) -> NtStatus;
        fn BCryptCreateHash(
            h_algorithm: AlgHandle,
            ph_hash: *mut HashHandle,
            pb_hash_object: *mut u8,
            cb_hash_object: u32,
            pb_secret: *const u8,
            cb_secret: u32,
            dw_flags: u32,
        ) -> NtStatus;
        fn BCryptHashData(
            h_hash: HashHandle,
            pb_input: *const u8,
            cb_input: u32,
            dw_flags: u32,
        ) -> NtStatus;
        fn BCryptFinishHash(
            h_hash: HashHandle,
            pb_output: *mut u8,
            cb_output: u32,
            dw_flags: u32,
        ) -> NtStatus;
        fn BCryptDestroyHash(h_hash: HashHandle) -> NtStatus;
    }

    struct AlgGuard(AlgHandle);
    impl Drop for AlgGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    BCryptCloseAlgorithmProvider(self.0, 0);
                }
            }
        }
    }
    struct HashGuard(HashHandle);
    impl Drop for HashGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    BCryptDestroyHash(self.0);
                }
            }
        }
    }

    // "SHA256\0" in UTF-16LE
    const ALG_SHA256: [u16; 7] = [b'S' as u16, b'H' as u16, b'A' as u16, b'2' as u16, b'5' as u16, b'6' as u16, 0];
    let mut alg: AlgHandle = null_mut();
    let status = unsafe { BCryptOpenAlgorithmProvider(&mut alg, ALG_SHA256.as_ptr(), null(), 0) };
    if status != 0 || alg.is_null() {
        return Err(std::io::Error::other(format!("BCryptOpenAlgorithmProvider failed: {status:#x}")));
    }
    let _alg_guard = AlgGuard(alg);

    let mut hash: HashHandle = null_mut();
    let status = unsafe { BCryptCreateHash(alg, &mut hash, null_mut(), 0, null(), 0, 0) };
    if status != 0 || hash.is_null() {
        return Err(std::io::Error::other(format!("BCryptCreateHash failed: {status:#x}")));
    }
    let _hash_guard = HashGuard(hash);

    let mut file = File::open(path)?;
    let mut buf = vec![0u8; 1024 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        let status = unsafe { BCryptHashData(hash, buf.as_ptr(), n as u32, 0) };
        if status != 0 {
            return Err(std::io::Error::other(format!("BCryptHashData failed: {status:#x}")));
        }
    }

    let mut digest = [0u8; 32];
    let status = unsafe { BCryptFinishHash(hash, digest.as_mut_ptr(), digest.len() as u32, 0) };
    if status != 0 {
        return Err(std::io::Error::other(format!("BCryptFinishHash failed: {status:#x}")));
    }
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    Ok(out)
}

const K256: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

struct Sha256 {
    state: [u32; 8],
    bit_len: u64,
    buf: [u8; 64],
    buf_len: usize,
}

impl Sha256 {
    fn new() -> Self {
        Self {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
                0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
            ],
            bit_len: 0,
            buf: [0u8; 64],
            buf_len: 0,
        }
    }

    fn update(&mut self, mut data: &[u8]) {
        self.bit_len = self.bit_len.wrapping_add((data.len() as u64).wrapping_mul(8));
        while !data.is_empty() {
            let take = (64 - self.buf_len).min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            data = &data[take..];
            if self.buf_len == 64 {
                let block = self.buf;
                self.compress(&block);
                self.buf_len = 0;
            }
        }
    }

    fn finalize_hex(mut self) -> String {
        self.buf[self.buf_len] = 0x80;
        self.buf_len += 1;
        if self.buf_len > 56 {
            for b in &mut self.buf[self.buf_len..64] {
                *b = 0;
            }
            let block = self.buf;
            self.compress(&block);
            self.buf_len = 0;
        }
        for b in &mut self.buf[self.buf_len..56] {
            *b = 0;
        }
        self.buf[56..64].copy_from_slice(&self.bit_len.to_be_bytes());
        let block = self.buf;
        self.compress(&block);

        let mut out = String::with_capacity(64);
        for word in self.state {
            out.push_str(&format!("{word:08x}"));
        }
        out
    }

    fn compress(&mut self, block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K256[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        self.state[0] = self.state[0].wrapping_add(a);
        self.state[1] = self.state[1].wrapping_add(b);
        self.state[2] = self.state[2].wrapping_add(c);
        self.state[3] = self.state[3].wrapping_add(d);
        self.state[4] = self.state[4].wrapping_add(e);
        self.state[5] = self.state[5].wrapping_add(f);
        self.state[6] = self.state[6].wrapping_add(g);
        self.state[7] = self.state[7].wrapping_add(h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sha256_bytes(data: &[u8]) -> String {
        let mut h = Sha256::new();
        h.update(data);
        h.finalize_hex()
    }

    #[test]
    fn sha256_matches_nist_vectors() {
        assert_eq!(
            sha256_bytes(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_bytes(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let tmp = tempfile::tempdir().unwrap();
        let p = tmp.path().join("sample.bin");
        let payload: Vec<u8> = (0..131072).map(|i| (i % 251) as u8).collect();
        std::fs::write(&p, &payload).unwrap();
        assert_eq!(sha256_file(&p).unwrap(), sha256_file_pure_rust(&p).unwrap());
    }

    #[test]
    fn discovers_and_validates_nexus_os_manifest_and_detects_tampering() {
        let tmp = tempfile::tempdir().unwrap();
        let img_dir = tmp.path().join("nexus-os").join("0.1.0");
        std::fs::create_dir_all(&img_dir).unwrap();
        let kernel = b"fake-arm64-kernel";
        let rootfs = b"fake-ext4-rootfs";
        std::fs::write(img_dir.join("Image"), kernel).unwrap();
        std::fs::write(img_dir.join("rootfs.ext4"), rootfs).unwrap();

        let manifest = serde_json::json!({
            "schema_version": 1,
            "os_id": "nexus",
            "os_name": "NEXUS OS",
            "version": "0.1.0",
            "codename": "genesis",
            "milestone": "M5.2",
            "architecture": "arm64",
            "machine_type": "virt",
            "cpu_model": "cortex-a57",
            "kernel_version": "6.18.7-nexus",
            "buildroot_version": "2026.02.3",
            "buildroot_branch": "2026.02.x",
            "init_system": "busybox-init",
            "libc": "glibc",
            "rootfs_format": "ext4",
            "rootfs_label": "NEXUS_ROOT",
            "recommended_ram_mb": 512,
            "recommended_vcpus": 2,
            "recommended_cmdline": "root=/dev/vda rootwait rw console=ttyAMA0",
            "boot_markers": ["NEXUS_OS_BOOT_COMPLETE", "nexus login:"],
            "built_at_utc": "2026-12-21T15:34:50Z",
            "artifacts": {
                "kernel": { "file": "Image", "size_bytes": kernel.len(), "sha256": sha256_bytes(kernel) },
                "rootfs": { "file": "rootfs.ext4", "size_bytes": rootfs.len(), "sha256": sha256_bytes(rootfs) }
            }
        });
        std::fs::write(img_dir.join("manifest.json"), manifest.to_string()).unwrap();

        let found = discover_nexus_os_images(tmp.path(), true);
        assert_eq!(found.len(), 1);
        assert!(found[0].verified);
        assert!(found[0].checksums_checked);

        // Tamper with rootfs and verify detection
        std::fs::write(img_dir.join("rootfs.ext4"), b"corrupt-ext4-roo").unwrap();
        let tampered = discover_nexus_os_images(tmp.path(), true);
        assert_eq!(tampered.len(), 1);
        assert!(!tampered[0].verified);
        assert!(tampered[0].verification_error.as_deref().unwrap().contains("SHA-256 mismatch"));
    }

    #[test]
    fn rejects_path_traversal_in_manifest_artifact() {
        let m = NexusOsManifest {
            schema_version: 1,
            os_id: "nexus".to_string(),
            os_name: "NEXUS OS".to_string(),
            version: "0.1.0".to_string(),
            codename: "genesis".to_string(),
            milestone: "M5.2".to_string(),
            build_profile: None,
            root_auth: None,
            non_root_user: None,
            ssh_enabled: None,
            architecture: "arm64".to_string(),
            machine_type: "virt".to_string(),
            cpu_model: "cortex-a57".to_string(),
            kernel_version: "6.18.7-nexus".to_string(),
            buildroot_version: "2026.02.3".to_string(),
            buildroot_branch: "2026.02.x".to_string(),
            init_system: "busybox-init".to_string(),
            libc: "glibc".to_string(),
            rootfs_format: "ext4".to_string(),
            rootfs_label: "NEXUS_ROOT".to_string(),
            persistent_log_dir: None,
            services: None,
            recommended_ram_mb: 512,
            recommended_vcpus: 2,
            recommended_cmdline: "root=/dev/vda console=ttyAMA0".to_string(),
            boot_markers: vec!["NEXUS_OS_BOOT_COMPLETE".to_string()],
            built_at_utc: "2026-12-21T00:00:00Z".to_string(),
            artifacts: BTreeMap::from([
                ("kernel".to_string(), NexusOsArtifact { file: "../evil".to_string(), size_bytes: 10, sha256: "0".repeat(64) }),
                ("rootfs".to_string(), NexusOsArtifact { file: "rootfs.ext4".to_string(), size_bytes: 10, sha256: "0".repeat(64) }),
            ]),
        };
        assert!(validate_manifest(&m).is_err());
    }

    #[test]
    fn detailed_discovery_reports_invalid_dirs_and_parses_m5_3_fields() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("nexus-os");
        let valid_dir = root.join("0.2.0");
        let missing_manifest_dir = root.join("no-manifest");
        let bad_json_dir = root.join("bad-json");
        let missing_artifact_dir = root.join("0.3.0");
        std::fs::create_dir_all(&valid_dir).unwrap();
        std::fs::create_dir_all(&missing_manifest_dir).unwrap();
        std::fs::create_dir_all(&bad_json_dir).unwrap();
        std::fs::create_dir_all(&missing_artifact_dir).unwrap();
        // Loose arbitrary file must be ignored completely.
        std::fs::write(root.join("random.bin"), b"not-an-os").unwrap();
        std::fs::write(bad_json_dir.join("manifest.json"), "{invalid").unwrap();

        let kernel = b"arm64-kernel-0.2";
        let rootfs = b"ext4-rootfs-0.2";
        std::fs::write(valid_dir.join("Image"), kernel).unwrap();
        std::fs::write(valid_dir.join("rootfs.ext4"), rootfs).unwrap();
        let manifest_02 = serde_json::json!({
            "schema_version": 1,
            "os_id": "nexus",
            "os_name": "NEXUS OS",
            "version": "0.2.0",
            "codename": "foundations",
            "milestone": "M5.3",
            "build_profile": "standard",
            "root_auth": "sha-crypt-shadow",
            "non_root_user": "nexus",
            "ssh_enabled": false,
            "architecture": "arm64",
            "machine_type": "virt",
            "cpu_model": "cortex-a57",
            "kernel_version": "6.18.7-nexus",
            "buildroot_version": "2026.02.3",
            "buildroot_branch": "2026.02.x",
            "init_system": "busybox-init",
            "libc": "glibc",
            "rootfs_format": "ext4",
            "rootfs_label": "NEXUS_ROOT",
            "persistent_log_dir": "/var/lib/nexus/log",
            "services": ["nexus-config", "nexus-health", "nexus-info", "nexus-log-rotate"],
            "recommended_ram_mb": 512,
            "recommended_vcpus": 2,
            "recommended_cmdline": "root=/dev/vda rootwait rw console=ttyAMA0",
            "boot_markers": ["NEXUS_OS_BOOT_COMPLETE", "nexus login:"],
            "built_at_utc": "2026-12-23T14:06:10Z",
            "artifacts": {
                "kernel": { "file": "Image", "size_bytes": kernel.len(), "sha256": sha256_bytes(kernel) },
                "rootfs": { "file": "rootfs.ext4", "size_bytes": rootfs.len(), "sha256": sha256_bytes(rootfs) }
            }
        });
        std::fs::write(valid_dir.join("manifest.json"), manifest_02.to_string()).unwrap();

        let mut manifest_03 = manifest_02.clone();
        manifest_03["version"] = serde_json::json!("0.3.0");
        std::fs::write(missing_artifact_dir.join("manifest.json"), manifest_03.to_string()).unwrap();

        let report = discover_nexus_os_images_detailed(tmp.path(), true);
        assert_eq!(report.images.len(), 2);
        assert_eq!(report.images[0].manifest.version, "0.2.0");
        assert!(report.images[0].verified);
        assert_eq!(report.images[0].manifest.build_profile.as_deref(), Some("standard"));
        assert_eq!(report.images[0].manifest.root_auth.as_deref(), Some("sha-crypt-shadow"));
        assert_eq!(report.images[0].manifest.non_root_user.as_deref(), Some("nexus"));
        assert_eq!(report.images[0].manifest.ssh_enabled, Some(false));
        assert_eq!(report.images[0].manifest.persistent_log_dir.as_deref(), Some("/var/lib/nexus/log"));
        assert_eq!(report.images[0].manifest.services.as_ref().map(|s| s.len()), Some(4));

        assert_eq!(report.images[1].manifest.version, "0.3.0");
        assert!(!report.images[1].files_present);
        assert!(!report.images[1].verified);

        assert_eq!(report.invalid_releases.len(), 2);
        assert_eq!(report.invalid_releases[0].dir_name, "bad-json");
        assert_eq!(report.invalid_releases[1].dir_name, "no-manifest");
        assert!(report.invalid_releases[1].error.contains("Missing manifest.json"));
    }
}
