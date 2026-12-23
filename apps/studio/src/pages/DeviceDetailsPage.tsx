import { ArrowLeft, Play, RefreshCw, Square, Terminal } from 'lucide-react';
import type { VmInspectReport } from '../lib/types';
import {
  detectVmOsLabel,
  formatBytes,
  formatTime,
  formatUptime,
  isNexusOsVm,
} from '../lib/api';
import {
  Button,
  KeyValueRow,
  LoadingState,
  Panel,
  StateBadge,
  TagBadge,
} from '../components/Ui';

export function DeviceDetailsPage({
  report,
  logs,
  loading,
  busy,
  onBack,
  onRefresh,
  onStart,
  onStop,
  onOpenConsole,
}: {
  report: VmInspectReport | null;
  logs: string[];
  loading: boolean;
  busy: boolean;
  onBack: () => void;
  onRefresh: () => void;
  onStart: (id: string) => void;
  onStop: (id: string) => void;
  onOpenConsole: (id: string) => void;
}) {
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
  const active = ['starting', 'running', 'booted', 'paused', 'stopping'].includes(
    vm.state.toLowerCase(),
  );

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

        <div className="flex items-center gap-2">
          <Button variant="secondary" onClick={onRefresh} loading={loading}>
            <RefreshCw className="h-3.5 w-3.5" /> Refresh
          </Button>
          <Button variant="secondary" onClick={() => onOpenConsole(vm.id)}>
            <Terminal className="h-3.5 w-3.5" /> Console
          </Button>
          {!active ? (
            <Button variant="primary" onClick={() => onStart(vm.id)} loading={busy}>
              <Play className="h-3.5 w-3.5" /> Start
            </Button>
          ) : (
            <Button variant="danger" onClick={() => onStop(vm.id)} loading={busy}>
              <Square className="h-3.5 w-3.5" /> Stop (QMP)
            </Button>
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
          <KeyValueRow label="Networking" value={vm.enable_user_network ? 'User-mode virtio-net' : 'Disabled'} />
          <KeyValueRow label="Serial Console" value={vm.enable_serial_console ? 'PL011 (ttyAMA0)' : 'Disabled'} mono />
          <KeyValueRow label="Kernel" value={vm.kernel_path ?? '—'} mono />
          <KeyValueRow label="Initrd" value={vm.initrd_path ?? '—'} mono />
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
            label="Last Shutdown"
            value={
              report.runtime?.shutdown_graceful === true
                ? 'Graceful (QMP)'
                : report.runtime?.shutdown_graceful === false
                  ? 'Forced termination'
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
            <p className="mt-2 text-[11px] text-zinc-500">
              Guest OS metrics: <span className="text-zinc-400">unavailable (no guest telemetry agent installed).</span>
            </p>
          </div>
        </Panel>
      </div>

      <div className="grid gap-6 lg:grid-cols-2">
        <Panel eyebrow="qemu-img" title="Storage & Disk Image">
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
        </Panel>

        <Panel eyebrow="Pre-Flight Check" title="Memory Safeguard">
          <KeyValueRow
            label="Decision"
            value={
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
            }
          />
          <KeyValueRow label="Guest + Overhead" value={`${report.memory_assessment.requested_vm_ram_mb} + ${report.memory_assessment.estimated_overhead_mb} MB`} mono />
          <KeyValueRow label="Host Free Now" value={`${report.memory_assessment.available_host_ram_mb} MB`} mono />
          <p className="mt-3 text-xs leading-relaxed text-zinc-400">
            {report.memory_assessment.message}
          </p>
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
    </div>
  );
}
