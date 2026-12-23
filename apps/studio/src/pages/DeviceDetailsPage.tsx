import { useState } from 'react';
import {
  ArrowLeft,
  Camera,
  Download,
  Pause,
  Play,
  RefreshCw,
  RotateCcw,
  RotateCw,
  Square,
  Terminal,
  Trash2,
} from 'lucide-react';
import type { SnapshotEntry, VmInspectReport } from '../lib/types';
import {
  detectVmOsLabel,
  formatBytes,
  formatTime,
  formatUptime,
  isNexusOsVm,
} from '../lib/api';
import {
  Button,
  ConfirmModal,
  KeyValueRow,
  LoadingState,
  Panel,
  StateBadge,
  TagBadge,
} from '../components/Ui';

export function DeviceDetailsPage({
  report,
  logs,
  snapshots,
  loading,
  busy,
  onBack,
  onRefresh,
  onStart,
  onStop,
  onPause,
  onResume,
  onRestart,
  onSetDisplay,
  onCreateSnapshot,
  onRestoreSnapshot,
  onDeleteSnapshot,
  onExportBundle,
  onOpenConsole,
}: {
  report: VmInspectReport | null;
  logs: string[];
  snapshots: SnapshotEntry[];
  loading: boolean;
  busy: boolean;
  onBack: () => void;
  onRefresh: () => void;
  onStart: (id: string) => void;
  onStop: (id: string) => void;
  onPause: (id: string) => void;
  onResume: (id: string) => void;
  onRestart: (id: string) => void;
  onSetDisplay: (id: string, backend: string) => void;
  onCreateSnapshot: (id: string, name: string) => Promise<void>;
  onRestoreSnapshot: (id: string, name: string) => Promise<void>;
  onDeleteSnapshot: (id: string, name: string) => Promise<void>;
  onExportBundle: (id: string) => Promise<void>;
  onOpenConsole: (id: string) => void;
}) {
  const [snapName, setSnapName] = useState('');
  const [snapBusy, setSnapBusy] = useState(false);
  const [delSnap, setDelSnap] = useState<string | null>(null);

  if (loading && !report) {
    return <LoadingState label="Inspecting VM configuration, disk image, and live process metrics…" />;
  }
  if (!report) {
    return (
      <Panel title="No device selected">
        <p className="text-xs text-zinc-400">Select a virtual machine from My Devices to inspect it.</p>
        <Button variant="secondary" className="mt-4" onClick={onBack}>
          Back to My Devices
        </Button>
      </Panel>
    );
  }

  const vm = report.record;
  const st = vm.state.toLowerCase();
  const active = ['starting', 'running', 'booted', 'paused', 'stopping'].includes(st);
  const paused = st === 'paused';

  const handleCreateSnap = async () => {
    if (!snapName.trim()) return;
    setSnapBusy(true);
    try {
      await onCreateSnapshot(vm.id, snapName.trim());
      setSnapName('');
    } finally {
      setSnapBusy(false);
    }
  };

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div className="flex items-center gap-3">
          <Button variant="ghost" size="xs" onClick={onBack}>
            <ArrowLeft className="h-3.5 w-3.5" /> Devices
          </Button>
          <div>
            <div className="flex items-center gap-2.5">
              <h2 className="text-xl font-semibold tracking-tight text-zinc-50">
                {vm.name}
              </h2>
              <StateBadge state={vm.state} />
            </div>
            <p className="mt-0.5 font-mono text-[11px] text-zinc-500">
              {vm.id} · {vm.architecture} / {vm.machine_type}
            </p>
          </div>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <Button variant="secondary" onClick={onRefresh} loading={loading}>
            <RefreshCw className="h-3.5 w-3.5" /> Refresh
          </Button>
          <Button variant="secondary" onClick={() => onOpenConsole(vm.id)}>
            <Terminal className="h-3.5 w-3.5" /> Console
          </Button>
          <Button variant="secondary" onClick={() => void onExportBundle(vm.id)}>
            <Download className="h-3.5 w-3.5" /> Export
          </Button>
          {!active ? (
            <Button variant="primary" onClick={() => onStart(vm.id)} loading={busy}>
              <Play className="h-3.5 w-3.5" /> Start
            </Button>
          ) : (
            <>
              {paused ? (
                <Button variant="primary" onClick={() => onResume(vm.id)} loading={busy}>
                  <Play className="h-3.5 w-3.5" /> Resume
                </Button>
              ) : (
                <Button variant="secondary" onClick={() => onPause(vm.id)} loading={busy}>
                  <Pause className="h-3.5 w-3.5" /> Pause
                </Button>
              )}
              <Button variant="secondary" onClick={() => onRestart(vm.id)} loading={busy}>
                <RotateCw className="h-3.5 w-3.5" /> Restart
              </Button>
              <Button variant="danger" onClick={() => onStop(vm.id)} loading={busy}>
                <Square className="h-3.5 w-3.5" /> Stop
              </Button>
            </>
          )}
        </div>
      </div>

      <div className="grid gap-6 lg:grid-cols-2">
        <Panel eyebrow="Configuration" title="Hardware & OS">
          <KeyValueRow label="Operating System" value={detectVmOsLabel(vm)} />
          <KeyValueRow label="Architecture / Machine" value={`${vm.architecture} / ${vm.machine_type}`} mono />
          <KeyValueRow label="CPU Model / Count" value={`${vm.cpu_model} · ${vm.vcpus} vCPU`} mono />
          <KeyValueRow label="Guest RAM" value={`${vm.ram_mb} MB`} mono />
          <KeyValueRow label="Effective Acceleration" value={report.effective_acceleration} mono />
          <KeyValueRow
            label="Display Backend"
            value={
              <select
                value={vm.display_backend}
                disabled={active}
                onChange={(e) => onSetDisplay(vm.id, e.target.value)}
                className="rounded border border-white/10 bg-obsidian px-2 py-0.5 font-mono text-[11px] text-zinc-100 disabled:opacity-50"
              >
                <option value="none">none (headless serial)</option>
                <option value="sdl">sdl (virtio-gpu window)</option>
                <option value="gtk">gtk (virtio-gpu window)</option>
              </select>
            }
          />
          <KeyValueRow label="Networking" value={vm.enable_user_network ? 'User-mode virtio-net' : 'Disabled'} />
          <KeyValueRow label="Serial Console" value={vm.enable_serial_console ? 'PL011 (ttyAMA0)' : 'Disabled'} mono />
          <KeyValueRow label="Kernel" value={vm.kernel_path ?? '—'} mono />
          <KeyValueRow label="Boot ISO" value={vm.iso_path ?? '—'} mono />
          {isNexusOsVm(vm) && (
            <KeyValueRow
              label="Disk Isolation"
              value="Dedicated writable ext4 copy (golden release image immutable)"
            />
          )}
        </Panel>

        <Panel eyebrow="Live Supervision" title="Runtime & Resource Metrics">
          <KeyValueRow label="Lifecycle State" value={<StateBadge state={vm.state} />} />
          <KeyValueRow label="QEMU PID" value={report.runtime?.pid ?? '—'} mono />
          <KeyValueRow label="QMP Port (localhost)" value={report.runtime?.qmp_port ?? '—'} mono />
          <KeyValueRow label="Serial Port (localhost)" value={report.runtime?.serial_port ?? '—'} mono />
          <KeyValueRow label="Last Boot Time" value={formatTime(vm.last_boot_at)} mono />
          <KeyValueRow
            label="Boot Proof"
            value={report.runtime?.boot_evidence ?? vm.boot_evidence ?? 'Not booted in current run'}
            mono
          />
          <KeyValueRow
            label="Guest Network (NAT)"
            value={
              !vm.enable_user_network
                ? 'Disabled'
                : report.guest_ip
                  ? `Leased ${report.guest_ip} (from guest DHCP)`
                  : 'Enabled · no guest DHCP lease detected'
            }
            mono
          />
          <KeyValueRow
            label="Last Shutdown"
            value={
              report.runtime?.shutdown_kind === 'graceful'
                ? 'Graceful (QMP powerdown)'
                : report.runtime?.shutdown_kind === 'forced'
                  ? 'Forced (QMP quit / kill)'
                  : report.runtime?.shutdown_kind === 'crashed'
                    ? 'Guest / QEMU crashed'
                    : report.runtime?.shutdown_kind === 'host_terminated'
                      ? 'Terminated externally'
                      : report.runtime?.shutdown_graceful === true
                        ? 'Graceful (QMP powerdown)'
                        : report.runtime?.shutdown_graceful === false
                          ? 'Forced / QMP quit fallback'
                          : '—'
            }
          />
          <div className="mt-4 rounded-lg border border-hairline bg-obsidian/60 p-3">
            <div className="flex items-center justify-between">
              <span className="font-mono text-[10px] uppercase tracking-wider text-zinc-500">
                Host QEMU Process Metrics
              </span>
              <TagBadge tone="info">Host-Side Only</TagBadge>
            </div>
            {report.host_process_metrics ? (
              <div className="mt-2 grid grid-cols-3 gap-2 text-xs">
                <div>
                  <p className="text-zinc-500">Process CPU</p>
                  <p className="font-mono text-zinc-100">{report.host_process_metrics.cpu_percent.toFixed(1)}%</p>
                </div>
                <div>
                  <p className="text-zinc-500">Process RSS</p>
                  <p className="font-mono text-zinc-100">{report.host_process_metrics.memory_used_mb} MB</p>
                </div>
                <div>
                  <p className="text-zinc-500">Uptime</p>
                  <p className="font-mono text-zinc-100">{formatUptime(report.host_process_metrics.uptime_seconds)}</p>
                </div>
              </div>
            ) : (
              <p className="mt-2 text-xs text-zinc-500">QEMU process is not currently running.</p>
            )}
          </div>
        </Panel>
      </div>

      <div className="grid gap-6 lg:grid-cols-2">
        <Panel
          eyebrow="Milestone 7 · Point-in-Time Recovery"
          title="Snapshots"
          action={<TagBadge tone="neutral">{snapshots.length} saved</TagBadge>}
        >
          <div className="mb-3 flex gap-2">
            <input
              type="text"
              value={snapName}
              onChange={(e) => setSnapName(e.target.value)}
              disabled={active || snapBusy || !vm.disk_path}
              placeholder="Snapshot name (e.g. baseline-1)"
              className="flex-1 rounded-md border border-white/10 bg-obsidian px-3 py-1.5 font-mono text-xs text-zinc-100 disabled:opacity-50"
            />
            <Button
              variant="primary"
              size="xs"
              disabled={active || !snapName.trim() || !vm.disk_path}
              loading={snapBusy}
              onClick={() => void handleCreateSnap()}
            >
              <Camera className="h-3.5 w-3.5" /> Create
            </Button>
          </div>
          {snapshots.length === 0 ? (
            <p className="text-xs text-zinc-500">
              {vm.disk_path
                ? 'No snapshots saved yet. Stop the VM before creating or restoring a snapshot.'
                : 'No persistent virtual disk attached.'}
            </p>
          ) : (
            <div className="divide-y divide-hairline">
              {snapshots.map((s) => (
                <div key={s.name} className="flex items-center justify-between py-2 text-xs">
                  <div>
                    <span className="font-mono text-zinc-100">{s.name}</span>
                    <span className="ml-2 font-mono text-[10px] text-zinc-500">
                      {s.kind}
                      {s.size_bytes ? ` · ${formatBytes(s.size_bytes)}` : ''}
                    </span>
                  </div>
                  <div className="flex items-center gap-1">
                    <Button
                      variant="ghost"
                      size="xs"
                      disabled={active}
                      onClick={() => void onRestoreSnapshot(vm.id, s.name)}
                    >
                      <RotateCcw className="h-3 w-3" /> Restore
                    </Button>
                    <Button
                      variant="ghost"
                      size="xs"
                      disabled={active}
                      onClick={() => setDelSnap(s.name)}
                    >
                      <Trash2 className="h-3 w-3 text-rose-400" />
                    </Button>
                  </div>
                </div>
              ))}
            </div>
          )}
        </Panel>

        <Panel eyebrow="qemu-img & Memory" title="Storage & Safeguard">
          {report.disk_info ? (
            <>
              <KeyValueRow label="Path" value={report.disk_info.filename} mono />
              <KeyValueRow label="Format" value={report.disk_info.format} mono />
              <KeyValueRow label="Virtual Size" value={formatBytes(report.disk_info['virtual-size'])} mono />
              <KeyValueRow label="Actual On-Disk Size" value={formatBytes(report.disk_info['actual-size'])} mono />
            </>
          ) : (
            <p className="text-xs text-zinc-500">{report.disk_status_note ?? 'No disk information available.'}</p>
          )}
          <div className="mt-3 rounded-lg border border-hairline bg-obsidian/60 p-3 text-xs">
            <div className="flex items-center justify-between">
              <span className="text-zinc-400">Memory Check</span>
              <TagBadge
                tone={
                  report.memory_assessment.decision === 'ok'
                    ? 'accent'
                    : report.memory_assessment.decision === 'warn'
                      ? 'warn'
                      : 'danger'
                }
              >
                {report.memory_assessment.decision}
              </TagBadge>
            </div>
            <p className="mt-1.5 text-zinc-400">{report.memory_assessment.message}</p>
          </div>
        </Panel>
      </div>

      <Panel
        eyebrow="Serial Output Tail"
        title="Recent Boot Logs"
        action={
          <Button variant="ghost" size="xs" onClick={() => onOpenConsole(vm.id)}>
            Open Full Console
          </Button>
        }
      >
        <pre className="max-h-72 overflow-auto rounded-lg border border-hairline bg-[#06080b] p-4 font-mono text-[11px] leading-5 text-zinc-300">
          {logs.length > 0 ? logs.slice(-40).join('\n') : '(serial log is empty)'}
        </pre>
      </Panel>

      {delSnap && (
        <ConfirmModal
          title={`Delete snapshot "${delSnap}"?`}
          description="This permanently removes the saved snapshot. The current VM disk remains intact."
          confirmLabel="Delete Snapshot"
          danger
          onConfirm={async () => {
            await onDeleteSnapshot(vm.id, delSnap);
            setDelSnap(null);
          }}
          onCancel={() => setDelSnap(null)}
        />
      )}
    </div>
  );
}
