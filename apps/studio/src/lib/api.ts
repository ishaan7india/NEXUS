import { invoke } from '@tauri-apps/api/core';
import type {
  ActivityEntry,
  AlpineImageInfo,
  AndroidDeviceInfo,
  AndroidOverview,
  AndroidRuntimeState,
  AvdInfo,
  CreateAvdPayload,
  CreateNexusOsVmPayload,
  CreateVmPayload,
  DeviceRecord,
  DiscoveredNexusOsImage,
  DoctorReport,
  FirstRunReport,
  NexusOsDiscoveryReport,
  OsEntry,
  SettingsPatch,
  SettingsSnapshot,
  SnapshotEntry,
  StorageSummary,
  SystemReport,
  VmExportBundle,
  VmInspectReport,
  VmRecord,
  VmStatusView,
  VmStopResult,
} from './types';

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauriRuntime()) {
    throw new Error(
      'NEXUS Studio desktop IPC is unavailable in a plain browser. Launch the Tauri desktop app.',
    );
  }
  return invoke<T>(cmd, args);
}

export const nexusApi = {
  getSystemInfo: () => call<SystemReport>('get_system_info'),
  runDoctor: () => call<DoctorReport>('run_doctor'),
  getOsCatalog: () => call<OsEntry[]>('get_os_catalog'),
  getAlpineImageInfo: () => call<AlpineImageInfo>('get_alpine_image_info'),
  listNexusOsImages: (verifyChecksums = false) =>
    call<NexusOsDiscoveryReport>('list_nexus_os_images', { verifyChecksums }),
  verifyNexusOsImage: (version: string) =>
    call<DiscoveredNexusOsImage>('verify_nexus_os_image', { version }),
  createNexusOsVm: (payload: CreateNexusOsVmPayload) =>
    call<VmRecord>('create_nexus_os_vm', { payload }),
  getStorageSummary: () => call<StorageSummary>('get_storage_summary'),
  getSettingsSnapshot: () => call<SettingsSnapshot>('get_settings_snapshot'),
  getRecentActivity: (limit = 25) =>
    call<ActivityEntry[]>('get_recent_activity', { limit }),

  listDevices: () => call<DeviceRecord[]>('list_devices'),
  listVms: () => call<VmRecord[]>('list_vms'),
  createVm: (payload: CreateVmPayload) => call<VmRecord>('create_vm', { payload }),
  inspectVm: (id: string) => call<VmInspectReport>('inspect_vm', { id }),
  getVmStatus: (id: string) => call<VmStatusView>('get_vm_status', { id }),
  startVm: (id: string, forceMemory = false) =>
    call<VmStatusView>('start_vm', { id, forceMemory }),
  stopVm: (id: string, force = false) => call<VmStopResult>('stop_vm', { id, force }),
  deleteVm: (id: string, confirmed: boolean, deleteDisk: boolean) =>
    call<VmRecord>('delete_vm', { id, confirmed, deleteDisk }),
  getVmLogs: (id: string, lines = 300) =>
    call<string[]>('get_vm_logs', { id, lines }),
  clearVmLogs: (id: string, confirmed: boolean) =>
    call<void>('clear_vm_logs', { id, confirmed }),
  pauseVm: (id: string) => call<VmStatusView>('pause_vm', { id }),
  resumeVm: (id: string) => call<VmStatusView>('resume_vm', { id }),
  restartVm: (id: string, forceMemory = false) =>
    call<VmStatusView>('restart_vm', { id, forceMemory }),
  setVmDisplayBackend: (id: string, backend: string) =>
    call<VmRecord>('set_vm_display_backend', { id, backend }),
  vmSerialSend: (id: string, command: string, waitSecs = 3) =>
    call<string>('vm_serial_send', { id, command, waitSecs }),
  listVmSnapshots: (id: string) =>
    call<SnapshotEntry[]>('list_vm_snapshots', { id }),
  createVmSnapshot: (id: string, name: string) =>
    call<SnapshotEntry>('create_vm_snapshot', { id, name }),
  restoreVmSnapshot: (id: string, name: string) =>
    call<void>('restore_vm_snapshot', { id, name }),
  deleteVmSnapshot: (id: string, name: string, confirmed: boolean) =>
    call<void>('delete_vm_snapshot', { id, name, confirmed }),
  exportVmBundle: (id: string, destPath: string) =>
    call<VmExportBundle>('export_vm_bundle', { id, destPath }),
  saveSettings: (patch: SettingsPatch) =>
    call<SettingsSnapshot>('save_settings', { patch }),
  getFirstRunReport: () => call<FirstRunReport>('get_first_run_report'),
  completeFirstRun: () => call<void>('complete_first_run'),

  getAndroidOverview: () => call<AndroidOverview>('get_android_overview'),
  createAndroidAvd: (payload: CreateAvdPayload) =>
    call<AvdInfo>('create_android_avd', { payload }),
  startAndroidAvd: (name: string, ramMb?: number, forceMemory = false) =>
    call<AndroidRuntimeState>('start_android_avd', { name, ramMb, forceMemory }),
  stopAndroidAvd: (name: string, force = false) =>
    call<AndroidRuntimeState>('stop_android_avd', { name, force }),
  deleteAndroidAvd: (name: string, confirmed: boolean) =>
    call<void>('delete_android_avd', { name, confirmed }),
  getAndroidDeviceInfo: (serial: string) =>
    call<AndroidDeviceInfo>('get_android_device_info', { serial }),
  listAndroidPackages: (serial: string, thirdPartyOnly = true) =>
    call<string[]>('list_android_packages', { serial, thirdPartyOnly }),
  installAndroidApk: (serial: string, apkPath: string) =>
    call<string>('install_android_apk', { serial, apkPath }),
  uninstallAndroidPackage: (serial: string, pkg: string) =>
    call<string>('uninstall_android_package', { serial, package: pkg }),
  launchAndroidApp: (serial: string, pkg: string) =>
    call<string>('launch_android_app', { serial, package: pkg }),
  forceStopAndroidApp: (serial: string, pkg: string) =>
    call<void>('force_stop_android_app', { serial, package: pkg }),
  getAndroidLogcat: (serial: string, lines = 150, filter?: string) =>
    call<string[]>('get_android_logcat', { serial, lines, filter }),
  clearAndroidLogcat: (serial: string) =>
    call<void>('clear_android_logcat', { serial }),
};

export function formatBytes(bytes: number | null | undefined): string {
  if (bytes === null || bytes === undefined) return '—';
  if (bytes < 1024) return `${bytes} B`;
  const kb = bytes / 1024;
  if (kb < 1024) return `${kb.toFixed(1)} KiB`;
  const mb = kb / 1024;
  if (mb < 1024) return `${mb.toFixed(1)} MiB`;
  return `${(mb / 1024).toFixed(2)} GiB`;
}

export function formatUptime(seconds: number): string {
  const h = Math.floor(seconds / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  const s = seconds % 60;
  if (h > 0) return `${h}h ${m}m ${s}s`;
  if (m > 0) return `${m}m ${s}s`;
  return `${s}s`;
}

export function detectVmOsLabel(vm: Pick<VmRecord, 'iso_path' | 'kernel_path'>): string {
  if (vm.kernel_path) {
    const normalized = vm.kernel_path.replace(/\\/g, '/');
    const match = normalized.match(/\/images\/nexus-os\/([^/]+)\//i);
    if (match?.[1]) {
      return `NEXUS OS ${match[1]}`;
    }
  }
  if (vm.iso_path?.toLowerCase().includes('alpine')) {
    return 'Alpine Linux 3.25.1';
  }
  return vm.kernel_path ? 'Custom Linux Kernel' : 'Unprovisioned OS';
}

export function isNexusOsVm(vm: Pick<VmRecord, 'kernel_path'>): boolean {
  if (!vm.kernel_path) return false;
  return vm.kernel_path.replace(/\\/g, '/').toLowerCase().includes('/images/nexus-os/');
}

export function formatTime(iso: string | null | undefined): string {
  if (!iso) return '—';
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return iso;
  return d.toLocaleString();
}
