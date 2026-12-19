export type ImplementationStatus =
  | 'PLANNED'
  | 'IN_PROGRESS'
  | 'IMPLEMENTED'
  | 'TESTED'
  | 'BLOCKED';

export type StudioRoute =
  | 'welcome'
  | 'dashboard'
  | 'devices'
  | 'create-device'
  | 'device-config'
  | 'emulator'
  | 'os-library'
  | 'nexus-os'
  | 'performance'
  | 'storage'
  | 'devtools'
  | 'settings';

export interface RouteMeta {
  id: StudioRoute;
  label: string;
  group: 'Workspace' | 'Platforms' | 'System';
  status: ImplementationStatus;
  milestone: string;
  description: string;
}

export const STUDIO_ROUTES: RouteMeta[] = [
  {
    id: 'welcome',
    label: 'Welcome',
    group: 'Workspace',
    status: 'IMPLEMENTED',
    milestone: 'M1',
    description: 'Platform overview, architecture status, and CLI quickstart.',
  },
  {
    id: 'dashboard',
    label: 'Dashboard',
    group: 'Workspace',
    status: 'PLANNED',
    milestone: 'M3',
    description: 'Live host telemetry, active VMs, and SQLite activity feed via Tauri IPC.',
  },
  {
    id: 'devices',
    label: 'Virtual Devices',
    group: 'Workspace',
    status: 'PLANNED',
    milestone: 'M3',
    description: 'Create, inspect, clone, start, stop, and delete managed virtual devices.',
  },
  {
    id: 'create-device',
    label: 'Create Device',
    group: 'Workspace',
    status: 'PLANNED',
    milestone: 'M3',
    description: 'Hardware-validated device provisioning wizard backed by nexus-core.',
  },
  {
    id: 'device-config',
    label: 'Device Configuration',
    group: 'Workspace',
    status: 'PLANNED',
    milestone: 'M3',
    description: 'CPU, RAM, display profile, storage, and honest per-OS sensor capability matrix.',
  },
  {
    id: 'emulator',
    label: 'Running Emulator',
    group: 'Workspace',
    status: 'PLANNED',
    milestone: 'M2–M4',
    description: 'Integrated viewport, serial console, and control bar for active VMs.',
  },
  {
    id: 'os-library',
    label: 'OS Library',
    group: 'Platforms',
    status: 'PLANNED',
    milestone: 'M4–M6',
    description: 'Android SDK images, NEXUS OS builds, KaiOS runtime, and iOS UI simulator profiles.',
  },
  {
    id: 'nexus-os',
    label: 'NEXUS OS Centre',
    group: 'Platforms',
    status: 'PLANNED',
    milestone: 'M5',
    description: 'ARM64 Linux kernel, userspace build pipeline, system services, and app SDK.',
  },
  {
    id: 'performance',
    label: 'Performance',
    group: 'System',
    status: 'PLANNED',
    milestone: 'M2–M3',
    description: 'Live CPU/RAM budgets tuned for a 16 GB Windows 11 host.',
  },
  {
    id: 'storage',
    label: 'Storage Manager',
    group: 'System',
    status: 'PLANNED',
    milestone: 'M3',
    description: 'Backing-path resolution, subst mapping warnings, disk usage, and safe deletion.',
  },
  {
    id: 'devtools',
    label: 'Developer Tools',
    group: 'System',
    status: 'PLANNED',
    milestone: 'M4',
    description: 'ADB shell, logcat stream, APK install/uninstall, and screenshot capture.',
  },
  {
    id: 'settings',
    label: 'Settings',
    group: 'System',
    status: 'PLANNED',
    milestone: 'M3',
    description: 'Storage paths, QEMU/Android SDK overrides, and conservative VM defaults.',
  },
];
