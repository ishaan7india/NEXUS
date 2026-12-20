use nexus_vm::{QemuDiscovery, QemuImgManager};

/// Real QEMU integration test. Runs real `qemu-img` create/info/resize only when QEMU is installed.
#[test]
fn real_qemu_img_roundtrip_if_installed() {
    let info = QemuDiscovery::discover(None);
    let Some(qemu_img) = info.qemu_img else {
        eprintln!("SKIP: qemu-img not installed on this host.");
        return;
    };

    let mgr = QemuImgManager::new(Some(qemu_img));
    let tmp = tempfile::tempdir().unwrap();
    let disk = tmp.path().join("test-arm64.qcow2");

    mgr.create_disk(&disk, 1, "qcow2").expect("create qcow2");
    let meta = mgr.inspect_disk(&disk).expect("inspect qcow2");
    assert_eq!(meta.format, "qcow2");
    assert_eq!(meta.virtual_size_bytes, 1024 * 1024 * 1024);

    mgr.resize_disk(&disk, 2).expect("resize qcow2");
    let meta2 = mgr.inspect_disk(&disk).expect("re-inspect qcow2");
    assert_eq!(meta2.virtual_size_bytes, 2 * 1024 * 1024 * 1024);
}
