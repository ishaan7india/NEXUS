import type { SettingsSnapshot, StorageSummary } from '../lib/types';
import { formatBytes } from '../lib/api';
import { KeyValueRow, LoadingState, Panel, TagBadge } from '../components/Ui';

export function SettingsPage({
  settings,
  storage,
  pollMs,
  onChangePollMs,
}: {
  settings: SettingsSnapshot | null;
  storage: StorageSummary | null;
  pollMs: number;
  onChangePollMs: (ms: number) => void;
}) {
  if (!settings) {
    return <LoadingState label="Reading live NEXUS configuration and storage paths…" />;
  }

  return (
    <div className="space-y-6">
      <div>
        <p className="font-mono text-[10px] uppercase tracking-[0.2em] text-zinc-500">
          Environment &amp; Safeguards
        </p>
        <h2 className="mt-1 text-2xl font-semibold tracking-tight text-zinc-50">
          Settings
        </h2>
        <p className="mt-1 text-xs text-zinc-400">
          Paths and resource limits are loaded from <code className="font-mono text-zinc-200">configurations/nexus.default.toml</code> (override via <code className="font-mono text-zinc-200">configurations/nexus.local.toml</code>).
        </p>
      </div>

      <div className="grid gap-6 lg:grid-cols-2">
        <Panel
          eyebrow="Storage Locations"
          title="Workspace & Directories"
          action={
            <TagBadge tone={storage?.workspace.cloud_sync_risk ? 'warn' : 'accent'}>
              {storage?.workspace.cloud_sync_risk ? 'Cloud Risk' : 'Local NTFS'}
            </TagBadge>
          }
        >
          <KeyValueRow label="Workspace Root" value={settings.workspace_root} mono />
          <KeyValueRow
            label="Resolved Backing Path"
            value={`${settings.resolved_backing_path}${settings.is_subst_mapped ? ' (subst)' : ''}`}
            mono
          />
          <KeyValueRow
            label="Images Directory"
            value={`${settings.images_dir} (${formatBytes(storage?.images_bytes)})`}
            mono
          />
          <KeyValueRow
            label="VMs Directory"
            value={`${settings.vms_dir} (${formatBytes(storage?.vms_bytes)})`}
            mono
          />
          <KeyValueRow
            label="Logs Directory"
            value={`${settings.logs_dir} (${formatBytes(storage?.logs_bytes)})`}
            mono
          />
          <KeyValueRow label="SQLite Database" value={settings.database_path} mono />
        </Panel>

        <Panel eyebrow="Virtualization Engine" title="QEMU Executable Paths">
          <KeyValueRow label="QEMU Binary Dir" value={settings.qemu_binary_dir ?? 'Not detected'} mono />
          <KeyValueRow label="qemu-system-aarch64" value={settings.qemu_aarch64_path ?? 'Missing'} mono />
          <KeyValueRow label="qemu-system-x86_64" value={settings.qemu_x86_64_path ?? 'Missing'} mono />
          <KeyValueRow label="qemu-img" value={settings.qemu_img_path ?? 'Missing'} mono />
          <KeyValueRow label="QEMU Version" value={settings.qemu_version ?? '—'} mono />
          <KeyValueRow label="qemu-img Version" value={settings.qemu_img_version ?? '—'} mono />
        </Panel>
      </div>

      <div className="grid gap-6 lg:grid-cols-2">
        <Panel eyebrow="16 GB Host Policy" title="Default VM Configuration & Limits">
          <KeyValueRow label="Default ARM64 RAM" value={`${settings.default_vm_ram_mb} MB`} mono />
          <KeyValueRow label="Max Safe ARM64 RAM" value={`${settings.max_vm_ram_mb} MB`} mono />
          <KeyValueRow label="Default vCPUs" value={`${settings.default_vm_vcpus}`} mono />
          <KeyValueRow label="Default Disk Size" value={`${settings.default_vm_disk_gb} GB (QCOW2)`} mono />
          <KeyValueRow label="Min Host RAM Headroom" value={`${settings.min_host_headroom_mb} MB`} mono />
          <KeyValueRow label="Max Concurrent Heavy VMs" value={`${settings.max_concurrent_heavy_vms}`} mono />
        </Panel>

        <Panel eyebrow="Desktop UI" title="Application Preferences">
          <div className="space-y-3 text-xs">
            <label className="block text-zinc-300">
              Live Status / Console Poll Interval
              <select
                value={pollMs}
                onChange={(e) => onChangePollMs(Number(e.target.value))}
                className="mt-1.5 block w-full rounded-md border border-white/10 bg-obsidian px-3 py-2 font-mono text-xs text-zinc-100 focus:border-accent/50 focus:outline-none"
              >
                <option value={2000}>2 seconds (responsive)</option>
                <option value={3000}>3 seconds (balanced)</option>
                <option value={5000}>5 seconds (low overhead)</option>
                <option value={0}>Manual refresh only</option>
              </select>
            </label>
            <p className="text-[11px] leading-relaxed text-zinc-500">
              Stored locally in the WebView profile. Lower polling rates reduce background CPU wakeups on battery-powered laptops.
            </p>
          </div>
        </Panel>
      </div>
    </div>
  );
}
