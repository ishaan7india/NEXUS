export type Architecture = 'arm64' | 'x86_64';
export type OsType = 'android' | 'ios-simulator' | 'kaios' | 'nexus-os';
export type ExecutionMode =
  | 'native_virtualization'
  | 'official_emulator'
  | 'development_simulator'
  | 'ui_simulator';
export type ImplementationStatus =
  | 'PLANNED'
  | 'IN_PROGRESS'
  | 'IMPLEMENTED'
  | 'TESTED'
  | 'BLOCKED';
export type CheckStatus = 'pass' | 'warn' | 'fail' | 'info';
export type VmState =
  | 'created'
  | 'starting'
  | 'running'
  | 'booted'
  | 'paused'
  | 'stopping'
  | 'stopped'
  | 'failed';
export type MemoryDecision = 'ok' | 'warn' | 'refuse';

export interface StorageReportDto {
  workspace_root: string;
  resolved_backing_path: string;
  is_subst_mapped: boolean;
  subst_source_drive: string | null;
  mount_point: string;
  total_bytes: number;
  available_bytes: number;
  cloud_sync_risk: boolean;
  cloud_sync_reason: string | null;
}

export interface VirtualizationReportDto {
  hypervisor_present: boolean;
  vbs_running: boolean | null;
  whpx_dll_present: boolean;
  hypervisor_platform_feature: string | null;
  virtual_machine_platform_feature: string | null;
  wmi_vt_flag: boolean | null;
  vt_status_note: string;
  recommended_acceleration: string;
  qemu_installed: boolean;
  qemu_version: string | null;
  qemu_bin_dir: string | null;
  qemu_targets: string[];
  qemu_accelerators: string[];
}

export interface ResourceBudgetDto {
  recommended_default_ram_mb: number;
  max_safe_vm_ram_mb: number;
  recommended_default_vcpus: number;
  max_safe_vm_vcpus: number;
  max_concurrent_heavy_vms: number;
  low_memory_warning: boolean;
  low_memory_message: string | null;
}

export interface ToolPresence {
  name: string;
  found: boolean;
  path: string | null;
  version: string | null;
}

export interface SystemReport {
  nexus_version: string;
  generated_at: string;
  os_name: string;
  os_version: string;
  host_arch: string;
  cpu_brand: string;
  physical_cores: number;
  logical_processors: number;
  total_ram_mb: number;
  available_ram_mb: number;
  gpu_name: string | null;
  storage: StorageReportDto;
  virtualization: VirtualizationReportDto;
  resource_budget: ResourceBudgetDto;
  tools: ToolPresence[];
}

export interface DoctorCheck {
  id: string;
  category: string;
  status: CheckStatus;
  summary: string;
  detail: string;
  remediation: string | null;
}

export interface DoctorReport {
  generated_at: string;
  overall_status: CheckStatus;
  passed: number;
  warnings: number;
  failed: number;
  checks: DoctorCheck[];
}

export interface OsEntry {
  os_type: OsType;
  display_name: string;
  execution_mode: ExecutionMode;
  implementation_status: ImplementationStatus;
  genuine_os_execution: boolean;
  default_architecture: Architecture;
  available_locally: boolean;
  detected_path: string | null;
  installed_versions: string[];
  notes: string;
}

export interface NexusOsArtifact {
  file: string;
  size_bytes: number;
  sha256: string;
}

export interface NexusOsManifest {
  schema_version: number;
  os_id: string;
  os_name: string;
  version: string;
  codename: string;
  milestone: string;
  build_profile?: string | null;
  root_auth?: string | null;
  non_root_user?: string | null;
  ssh_enabled?: boolean | null;
  architecture: string;
  machine_type: string;
  cpu_model: string;
  kernel_version: string;
  buildroot_version: string;
  buildroot_branch: string;
  init_system: string;
  libc: string;
  rootfs_format: string;
  rootfs_label: string;
  persistent_log_dir?: string | null;
  services?: string[] | null;
  recommended_ram_mb: number;
  recommended_vcpus: number;
  recommended_cmdline: string;
  boot_markers: string[];
  built_at_utc: string;
  artifacts: Record<string, NexusOsArtifact>;
}

export interface DiscoveredNexusOsImage {
  manifest_path: string;
  image_dir: string;
  kernel_path: string;
  rootfs_path: string;
  manifest: NexusOsManifest;
  files_present: boolean;
  checksums_checked: boolean;
  verified: boolean;
  verification_error: string | null;
}

export interface InvalidNexusOsRelease {
  dir_name: string;
  path: string;
  error: string;
}

export interface NexusOsDiscoveryReport {
  images: DiscoveredNexusOsImage[];
  invalid_releases: InvalidNexusOsRelease[];
}

export interface CreateNexusOsVmPayload {
  name: string;
  version: string | null;
  vcpus: number | null;
  ram_mb: number | null;
}

export interface SnapshotEntry {
  name: string;
  kind: string;
  size_bytes: number | null;
  created_at: string | null;
}

export interface VmExportBundle {
  schema_version: number;
  exported_at: string;
  vm: VmRecord;
  disk_sha256: string | null;
  disk_size_bytes: number | null;
}

export interface FirstRunCheckItem {
  id: string;
  label: string;
  required: boolean;
  installed: boolean;
  detail: string;
  remediation: string | null;
}

export interface FirstRunReport {
  completed: boolean;
  workspace_root: string;
  resolved_backing_path: string;
  is_subst_mapped: boolean;
  items: FirstRunCheckItem[];
}

export interface SettingsPatch {
  qemu_binary_dir?: string;
  qemu_aarch64_path?: string;
  qemu_img_path?: string;
  android_sdk_dir?: string;
  default_vm_ram_mb?: number;
  max_vm_ram_mb?: number;
  default_vm_vcpus?: number;
  default_vm_disk_gb?: number;
  min_host_headroom_mb?: number;
  max_concurrent_heavy_vms?: number;
}

export interface AlpineImageInfo {
  version: string;
  arch: string;
  ready: boolean;
  iso_path: string | null;
  iso_bytes: number | null;
  kernel_path: string | null;
  kernel_bytes: number | null;
  initrd_path: string | null;
  initrd_bytes: number | null;
  modloop_path: string | null;
  modloop_bytes: number | null;
}

export interface StorageSummary {
  workspace: StorageReportDto;
  images_bytes: number;
  vms_bytes: number;
  logs_bytes: number;
}

export interface SettingsSnapshot {
  workspace_root: string;
  resolved_backing_path: string;
  is_subst_mapped: boolean;
  images_dir: string;
  vms_dir: string;
  logs_dir: string;
  database_path: string;
  qemu_binary_dir: string | null;
  qemu_aarch64_path: string | null;
  qemu_x86_64_path: string | null;
  qemu_img_path: string | null;
  qemu_version: string | null;
  qemu_img_version: string | null;
  default_vm_ram_mb: number;
  max_vm_ram_mb: number;
  default_vm_vcpus: number;
  default_vm_disk_gb: number;
  min_host_headroom_mb: number;
  max_concurrent_heavy_vms: number;
}

export interface ActivityEntry {
  id: number;
  device_id: string | null;
  action: string;
  detail: string;
  created_at: string;
}

export interface DeviceRecord {
  id: string;
  name: string;
  manufacturer: string;
  os_type: OsType;
  os_version: string;
  architecture: Architecture;
  storage_path: string;
  status: string;
  created_at: string;
}

export interface VmRecord {
  id: string;
  name: string;
  architecture: Architecture;
  machine_type: string;
  cpu_model: string;
  vcpus: number;
  ram_mb: number;
  disk_gb: number;
  disk_path: string | null;
  iso_path: string | null;
  kernel_path: string | null;
  initrd_path: string | null;
  cmdline: string | null;
  acceleration: string;
  display_backend: string;
  enable_serial_console: boolean;
  enable_user_network: boolean;
  serial_log_path: string | null;
  state: string;
  pid: number | null;
  qmp_port: number | null;
  boot_evidence: string | null;
  last_exit_code: number | null;
  last_error: string | null;
  created_at: string;
  updated_at: string;
  last_boot_at: string | null;
}

export interface VmRuntimeState {
  vm_id: string;
  pid: number | null;
  program: string;
  state: VmState;
  qmp_port: number | null;
  serial_port?: number | null;
  serial_log_path: string | null;
  stderr_log_path: string | null;
  started_at: string | null;
  stopped_at: string | null;
  boot_detected_at: string | null;
  boot_evidence: string | null;
  last_exit_code: number | null;
  last_error: string | null;
  shutdown_graceful: boolean | null;
  shutdown_kind?: 'graceful' | 'forced' | 'crashed' | 'host_terminated' | null;
}

export interface VmMetrics {
  id: string;
  cpu_percent: number;
  memory_used_mb: number;
  uptime_seconds: number;
}

export interface DiskInfo {
  filename: string;
  format: string;
  'virtual-size': number;
  'actual-size': number;
  'backing-filename': string | null;
}

export interface MemoryAssessment {
  decision: MemoryDecision;
  requested_vm_ram_mb: number;
  estimated_overhead_mb: number;
  total_estimated_mb: number;
  available_host_ram_mb: number;
  projected_remaining_mb: number;
  message: string;
}

export interface VmInspectReport {
  record: VmRecord;
  effective_acceleration: string;
  acceleration_note: string | null;
  runtime: VmRuntimeState | null;
  host_process_metrics: VmMetrics | null;
  disk_info: DiskInfo | null;
  disk_status_note: string | null;
  memory_assessment: MemoryAssessment;
  guest_ip?: string | null;
}

export interface VmStatusView {
  id: string;
  name: string;
  state: VmState;
  pid: number | null;
  boot_evidence: string | null;
  last_error: string | null;
  serial_log_path: string | null;
}

export interface VmStopResult {
  id: string;
  state: VmState;
  graceful: boolean;
  message: string;
}

export interface CreateVmPayload {
  name: string;
  architecture: Architecture;
  machine_type: string | null;
  cpu_model: string | null;
  vcpus: number | null;
  ram_mb: number | null;
  disk_gb: number | null;
  disk_path: string | null;
  iso_path: string | null;
  create_disk: boolean;
  kernel_path: string | null;
  initrd_path: string | null;
  cmdline: string | null;
  display_backend: string | null;
  enable_user_network: boolean;
  enable_serial_console: boolean;
}

export interface SystemImageInfo {
  package_id: string;
  api_level: string;
  tag: string;
  abi: string;
  path: string;
}

export interface AndroidSdkDetails {
  installed: boolean;
  ready_for_emulator: boolean;
  sdk_dir: string | null;
  adb_path: string | null;
  adb_version: string | null;
  emulator_path: string | null;
  emulator_version: string | null;
  sdkmanager_path: string | null;
  avdmanager_path: string | null;
  java_path: string | null;
  java_version: string | null;
  installed_platforms: string[];
  installed_system_images: SystemImageInfo[];
  avd_names: string[];
}

export interface AndroidDoctorReport {
  overall_status: CheckStatus;
  sdk: AndroidSdkDetails;
  checks: DoctorCheck[];
}

export interface AvdInfo {
  name: string;
  path: string;
  api_level: string | null;
  abi: string | null;
  tag: string | null;
  system_image_rel: string | null;
  device_name: string | null;
  ram_mb: number | null;
  disk_size: string | null;
  screen_width: number | null;
  screen_height: number | null;
  screen_density: number | null;
  gpu_mode: string | null;
  orientation: string | null;
}

export interface AndroidRuntimeState {
  avd_name: string;
  pid: number | null;
  serial: string | null;
  state: string;
  started_at: string | null;
  stopped_at: string | null;
  last_error: string | null;
}

export interface EmulatorHostMetrics {
  pid: number;
  cpu_percent: number;
  memory_used_mb: number;
  launcher_memory_mb: number;
  process_count: number;
  child_processes: string[];
  uptime_seconds: number;
}

export interface AndroidAvdView {
  info: AvdInfo;
  runtime: AndroidRuntimeState;
  host_process_metrics: EmulatorHostMetrics | null;
  memory_warning: string | null;
}

export interface AdbDevice {
  serial: string;
  state: string;
  product: string | null;
  model: string | null;
  device: string | null;
  transport_id: string | null;
  is_emulator: boolean;
}

export interface AndroidDeviceInfo {
  serial: string;
  model: string | null;
  manufacturer: string | null;
  android_version: string | null;
  api_level: string | null;
  abi: string | null;
  screen_size: string | null;
  screen_density: string | null;
  boot_completed: boolean;
  battery: { level: number | null; status: string | null; powered: string | null };
}

export interface AndroidOverview {
  sdk: AndroidSdkDetails;
  doctor: AndroidDoctorReport;
  avds: AndroidAvdView[];
  adb_devices: AdbDevice[];
  running_emulators: number;
}

export interface CreateAvdPayload {
  name: string;
  system_image_package: string;
  device_profile: string | null;
  ram_mb: number | null;
  disk_gb: number | null;
  screen_width: number | null;
  screen_height: number | null;
  screen_density: number | null;
}
