import {
  Activity,
  ArrowRight,
  Cpu,
  HardDrive,
  RefreshCw,
  ShieldCheck,
  Terminal,
} from 'lucide-react';
import type {
  ActivityEntry,
  AlpineImageInfo,
  AndroidOverview,
  DoctorReport,
  NexusOsDiscoveryReport,
  OsEntry,
  SystemReport,
  VmRecord,
} from '../lib/types';
import { formatBytes, formatTime } from '../lib/api';
import { Button, LoadingState, Panel, StateBadge, StatTile, TagBadge } from '../components/Ui';

export function DashboardPage({
  system,
  doctor,
  vms,
  osCatalog,
  alpine,
  nexusOs,
  android,
  activity,
  loading,
  onRefresh,
  onInspectVm,
  onOpenConsole,
  onNavigate,
}: {
  system: SystemReport | null;
  doctor: DoctorReport | null;
  vms: VmRecord[];
  osCatalog: OsEntry[];
  alpine: AlpineImageInfo | null;
  nexusOs: NexusOsDiscoveryReport | null;
  android: AndroidOverview | null;
  activity: ActivityEntry[];
  loading: boolean;
  onRefresh: () => void;
  onInspectVm: (id: string) => void;
  onOpenConsole: (id: string) => void;
  onNavigate: (page: 'devices' | 'create' | 'os' | 'settings' | 'android') => void;
}) {
  if (loading && !system) {
    return <LoadingState label="Probing host hardware, QEMU, storage, and SQLite state…" />;
  }

  const runningVms = vms.filter((v) =>
    ['starting', 'running', 'booted', 'paused', 'stopping'].includes(v.state.toLowerCase()),
  );
  const ramUsedMb = system ? system.total_ram_mb - system.available_ram_mb : 0;
  const ramPct = system && system.total_ram_mb > 0 ? Math.round((ramUsedMb / system.total_ram_mb) * 100) : 0;
  const validNexusReleases = (nexusOs?.images ?? []).filter(
    (img) => img.files_present && img.verified,
  );
  const latestNexus =
    validNexusReleases.length > 0
      ? validNexusReleases[validNexusReleases.length - 1]
      : null;
  const readyPlatforms =
    (alpine?.ready ? 1 : 0) +
    (validNexusReleases.length > 0 && system?.virtualization.qemu_installed ? 1 : 0) +
    osCatalog.filter((o) => o.available_locally && o.os_type === 'android').length;

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <p className="font-mono text-[10px] uppercase tracking-[0.2em] text-accent">
            Live Host &amp; Virtualization Overview
          </p>
          <h2 className="mt-1 text-2xl font-semibold tracking-tight text-zinc-50">
            NEXUS Control Plane
          </h2>
          <p className="mt-1 text-xs text-zinc-400">
            Every metric below is read directly from the host OS, {system?.virtualization.qemu_version ?? 'QEMU'}, filesystem, and SQLite via Tauri IPC.
          </p>
        </div>
        <div className="flex items-center gap-2">
          <Button variant="secondary" onClick={onRefresh} loading={loading}>
            <RefreshCw className="h-3.5 w-3.5" />
            Refresh
          </Button>
          <Button variant="primary" onClick={() => onNavigate('create')}>
            Create Device
          </Button>
        </div>
      </div>

      {system?.resource_budget.low_memory_warning && (
        <div className="rounded-lg border border-amber-400/25 bg-amber-400/[0.07] px-4 py-3 text-xs text-amber-200">
          <strong className="font-medium text-amber-100">Host RAM Advisory:</strong>{' '}
          {system.resource_budget.low_memory_message} Default ARM64 VM safeguard remains{' '}
          <span className="font-mono">512 MB</span>.
        </div>
      )}

      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        <StatTile
          label="Host Memory"
          value={system ? `${system.available_ram_mb} MB` : '—'}
          sublabel={
            system
              ? `free of ${system.total_ram_mb} MB (${ramPct}% used)`
              : 'unavailable'
          }
          tone={system && system.available_ram_mb < 1500 ? 'warn' : 'default'}
        />
        <StatTile
          label="Available Storage"
          value={system ? formatBytes(system.storage.available_bytes) : '—'}
          sublabel={
            system
              ? `${system.storage.resolved_backing_path}${system.storage.is_subst_mapped ? ' (subst)' : ''}`
              : 'unavailable'
          }
        />
        <StatTile
          label="Virtual Machines"
          value={`${vms.length}`}
          sublabel={`${runningVms.length} currently active`}
          tone={runningVms.length > 0 ? 'accent' : 'default'}
        />
        <StatTile
          label="Virtualization"
          value={system?.virtualization.qemu_installed ? 'QEMU Ready' : 'Missing'}
          sublabel={system?.virtualization.qemu_version ?? 'Install QEMU for ARM64 boot'}
          tone={system?.virtualization.qemu_installed ? 'accent' : 'warn'}
        />
      </div>

      <div className="grid gap-6 lg:grid-cols-5">
        <Panel
          eyebrow="Registered Fleet"
          title="Virtual Machines"
          className="lg:col-span-3"
          action={
            <Button variant="ghost" size="xs" onClick={() => onNavigate('devices')}>
              View all <ArrowRight className="h-3 w-3" />
            </Button>
          }
        >
          {vms.length === 0 ? (
            <p className="text-xs text-zinc-500">
              No virtual machines registered yet. Create your first ARM64 Linux VM to begin.
            </p>
          ) : (
            <div className="divide-y divide-hairline">
              {vms.slice(0, 5).map((vm) => (
                <div
                  key={vm.id}
                  className="flex flex-wrap items-center justify-between gap-3 py-3 first:pt-0 last:pb-0"
                >
                  <div className="min-w-0">
                    <div className="flex items-center gap-2.5">
                      <span className="truncate text-sm font-medium text-zinc-100">
                        {vm.name}
                      </span>
                      <StateBadge state={vm.state} />
                    </div>
                    <p className="mt-0.5 font-mono text-[11px] text-zinc-500">
                      {vm.id} · {vm.architecture} / {vm.machine_type} · {vm.vcpus} vCPU · {vm.ram_mb} MB RAM · {vm.acceleration}
                    </p>
                  </div>
                  <div className="flex items-center gap-1.5">
                    <Button variant="ghost" size="xs" onClick={() => onOpenConsole(vm.id)}>
                      <Terminal className="h-3 w-3" /> Console
                    </Button>
                    <Button variant="secondary" size="xs" onClick={() => onInspectVm(vm.id)}>
                      Inspect
                    </Button>
                  </div>
                </div>
              ))}
            </div>
          )}
        </Panel>

        <Panel
          eyebrow="Host Hardware & Engines"
          title="System Profile"
          className="lg:col-span-2"
          action={
            <Button variant="ghost" size="xs" onClick={() => onNavigate('settings')}>
              Settings
            </Button>
          }
        >
          <div className="space-y-3 text-xs">
            <div className="flex items-start gap-2.5">
              <Cpu className="mt-0.5 h-3.5 w-3.5 shrink-0 text-zinc-500" />
              <div>
                <p className="font-medium text-zinc-200">{system?.cpu_brand ?? '—'}</p>
                <p className="text-zinc-500">
                  {system ? `${system.physical_cores} cores / ${system.logical_processors} logical · ${system.host_arch}` : '—'}
                </p>
              </div>
            </div>
            <div className="flex items-start gap-2.5">
              <ShieldCheck className="mt-0.5 h-3.5 w-3.5 shrink-0 text-zinc-500" />
              <div>
                <p className="font-medium text-zinc-200">
                  Acceleration &amp; Hypervisor
                </p>
                <p className="text-zinc-500">
                  x86_64: {system?.virtualization.recommended_acceleration ?? '—'} · ARM64: tcg (software emulation)
                </p>
              </div>
            </div>
            <div className="flex items-start gap-2.5">
              <HardDrive className="mt-0.5 h-3.5 w-3.5 shrink-0 text-zinc-500" />
              <div>
                <p className="font-medium text-zinc-200">
                  NEXUS OS {latestNexus ? latestNexus.manifest.version : '—'} (ARM64)
                </p>
                <p className="text-zinc-500">
                  {validNexusReleases.length > 0
                    ? `${validNexusReleases.length} release(s) detected${latestNexus?.manifest.build_profile ? ` · ${latestNexus.manifest.build_profile} profile` : ''}`
                    : 'No verified manifest releases found'}
                </p>
              </div>
            </div>
            <div className="flex items-start gap-2.5">
              <HardDrive className="mt-0.5 h-3.5 w-3.5 shrink-0 text-zinc-500" />
              <div>
                <p className="font-medium text-zinc-200">
                  Alpine Linux {alpine?.version ?? '—'} (ARM64)
                </p>
                <p className="text-zinc-500">
                  {alpine?.ready ? 'Verified ISO + kernel + initramfs ready locally' : 'Image not found locally'}
                </p>
              </div>
            </div>
            <div className="flex items-start gap-2.5">
              <HardDrive className="mt-0.5 h-3.5 w-3.5 shrink-0 text-zinc-500" />
              <div>
                <p className="font-medium text-zinc-200">
                  Android SDK &amp; Emulator
                </p>
                <p className="text-zinc-500">
                  {android?.sdk.ready_for_emulator
                    ? `Emulator ${android.sdk.emulator_version ?? ''} · ${android.avds.length} AVD(s) · ${android.running_emulators} running`
                    : 'Not installed (official SDK setup required)'}
                </p>
              </div>
            </div>
            <div className="flex flex-wrap items-center gap-2 pt-2">
              <TagBadge tone={readyPlatforms > 0 ? 'accent' : 'neutral'}>
                {readyPlatforms} Bootable Runtime{readyPlatforms === 1 ? '' : 's'}
              </TagBadge>
              <button type="button" onClick={() => onNavigate('android')}>
                <TagBadge tone={android?.sdk.ready_for_emulator ? 'accent' : 'warn'}>
                  Android: {android?.sdk.ready_for_emulator ? 'Ready' : 'Setup Req'}
                </TagBadge>
              </button>
              {doctor && (
                <TagBadge
                  tone={
                    doctor.overall_status === 'fail'
                      ? 'danger'
                      : doctor.overall_status === 'warn'
                        ? 'warn'
                        : 'accent'
                  }
                >
                  Doctor: {doctor.passed}P / {doctor.warnings}W / {doctor.failed}F
                </TagBadge>
              )}
            </div>
          </div>
        </Panel>
      </div>

      <Panel
        eyebrow="SQLite Audit Feed"
        title="Recent Activity"
        action={
          <span className="flex items-center gap-1.5 font-mono text-[10px] text-zinc-500">
            <Activity className="h-3 w-3" /> Live from nexus.db
          </span>
        }
      >
        {activity.length === 0 ? (
          <p className="text-xs text-zinc-500">No activity entries recorded yet.</p>
        ) : (
          <div className="max-h-60 space-y-2 overflow-y-auto pr-1">
            {activity.map((item) => (
              <div
                key={item.id}
                className="flex flex-wrap items-baseline justify-between gap-2 rounded-md border border-hairline bg-obsidian/50 px-3 py-2 text-xs"
              >
                <div className="min-w-0 flex-1">
                  <span className="font-mono text-[10px] uppercase tracking-wider text-accent">
                    {item.action}
                  </span>
                  {item.device_id && (
                    <span className="ml-2 font-mono text-[10px] text-zinc-500">
                      {item.device_id}
                    </span>
                  )}
                  <p className="mt-0.5 text-zinc-300">{item.detail}</p>
                </div>
                <span className="shrink-0 font-mono text-[10px] text-zinc-500">
                  {formatTime(item.created_at)}
                </span>
              </div>
            ))}
          </div>
        )}
      </Panel>
    </div>
  );
}
