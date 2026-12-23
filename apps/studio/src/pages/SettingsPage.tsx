import { useEffect, useState } from 'react';
import { Save } from 'lucide-react';
import type { SettingsPatch, SettingsSnapshot, StorageSummary } from '../lib/types';
import { formatBytes } from '../lib/api';
import { Button, ErrorBanner, KeyValueRow, LoadingState, Panel, TagBadge } from '../components/Ui';

export function SettingsPage({
  settings,
  storage,
  pollMs,
  onChangePollMs,
  onSaveSettings,
  onOpenSetupWizard,
}: {
  settings: SettingsSnapshot | null;
  storage: StorageSummary | null;
  pollMs: number;
  onChangePollMs: (ms: number) => void;
  onSaveSettings: (patch: SettingsPatch) => Promise<void>;
  onOpenSetupWizard: () => void;
}) {
  const [ramMb, setRamMb] = useState(512);
  const [maxRamMb, setMaxRamMb] = useState(1024);
  const [vcpus, setVcpus] = useState(2);
  const [diskGb, setDiskGb] = useState(4);
  const [headroomMb, setHeadroomMb] = useState(512);
  const [maxConcurrent, setMaxConcurrent] = useState(1);
  const [qemuDir, setQemuDir] = useState('');
  const [saving, setSaving] = useState(false);
  const [err, setErr] = useState<string | null>(null);

  useEffect(() => {
    if (!settings) return;
    setRamMb(settings.default_vm_ram_mb);
    setMaxRamMb(settings.max_vm_ram_mb);
    setVcpus(settings.default_vm_vcpus);
    setDiskGb(settings.default_vm_disk_gb);
    setHeadroomMb(settings.min_host_headroom_mb);
    setMaxConcurrent(settings.max_concurrent_heavy_vms);
    setQemuDir(settings.qemu_binary_dir ?? '');
  }, [settings]);

  if (!settings) {
    return <LoadingState label="Reading live NEXUS configuration and storage paths…" />;
  }

  const save = async () => {
    setErr(null);
    setSaving(true);
    try {
      await onSaveSettings({
        default_vm_ram_mb: ramMb,
        max_vm_ram_mb: maxRamMb,
        default_vm_vcpus: vcpus,
        default_vm_disk_gb: diskGb,
        min_host_headroom_mb: headroomMb,
        max_concurrent_heavy_vms: maxConcurrent,
        qemu_binary_dir: qemuDir,
      });
    } catch (e) {
      setErr(e instanceof Error ? e.message : String(e));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <p className="font-mono text-[10px] uppercase tracking-[0.2em] text-zinc-500">
            Environment &amp; Safeguards
          </p>
          <h2 className="mt-1 text-2xl font-semibold tracking-tight text-zinc-50">
            Settings
          </h2>
          <p className="mt-1 text-xs text-zinc-400">
            Changes persist atomically to{' '}
            <code className="font-mono text-zinc-200">configurations/nexus.local.toml</code>{' '}
            while leaving <code className="font-mono text-zinc-200">nexus.default.toml</code> untouched.
          </p>
        </div>
        <div className="flex items-center gap-2">
          <Button variant="secondary" onClick={onOpenSetupWizard}>
            Setup Diagnostics
          </Button>
          <Button variant="primary" loading={saving} onClick={() => void save()}>
            <Save className="h-3.5 w-3.5" /> Save Overrides
          </Button>
        </div>
      </div>

      {err && <ErrorBanner message={err} onDismiss={() => setErr(null)} />}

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
          <label className="mb-3 block text-xs text-zinc-300">
            QEMU Binary Directory Override
            <input
              value={qemuDir}
              onChange={(e) => setQemuDir(e.target.value)}
              placeholder="Auto-discover from PATH / Program Files"
              className="mt-1.5 block w-full rounded-md border border-white/10 bg-obsidian px-3 py-1.5 font-mono text-xs text-zinc-100 focus:border-accent/50 focus:outline-none"
            />
          </label>
          <KeyValueRow label="qemu-system-aarch64" value={settings.qemu_aarch64_path ?? 'Missing'} mono />
          <KeyValueRow label="qemu-system-x86_64" value={settings.qemu_x86_64_path ?? 'Missing'} mono />
          <KeyValueRow label="qemu-img" value={settings.qemu_img_path ?? 'Missing'} mono />
          <KeyValueRow label="QEMU Version" value={settings.qemu_version ?? '—'} mono />
          <KeyValueRow label="qemu-img Version" value={settings.qemu_img_version ?? '—'} mono />
        </Panel>
      </div>

      <div className="grid gap-6 lg:grid-cols-2">
        <Panel eyebrow="16 GB Host Policy" title="Editable VM Defaults & Limits">
          <div className="grid grid-cols-2 gap-3 text-xs">
            <label className="text-zinc-300">
              Default RAM (MB)
              <input
                type="number"
                min={128}
                max={4096}
                step={128}
                value={ramMb}
                onChange={(e) => setRamMb(Number(e.target.value))}
                className="mt-1 block w-full rounded border border-white/10 bg-obsidian px-2.5 py-1.5 font-mono text-zinc-100"
              />
            </label>
            <label className="text-zinc-300">
              Max Safe RAM (MB)
              <input
                type="number"
                min={256}
                max={8192}
                step={128}
                value={maxRamMb}
                onChange={(e) => setMaxRamMb(Number(e.target.value))}
                className="mt-1 block w-full rounded border border-white/10 bg-obsidian px-2.5 py-1.5 font-mono text-zinc-100"
              />
            </label>
            <label className="text-zinc-300">
              Default vCPUs
              <input
                type="number"
                min={1}
                max={8}
                value={vcpus}
                onChange={(e) => setVcpus(Number(e.target.value))}
                className="mt-1 block w-full rounded border border-white/10 bg-obsidian px-2.5 py-1.5 font-mono text-zinc-100"
              />
            </label>
            <label className="text-zinc-300">
              Default Disk (GB)
              <input
                type="number"
                min={1}
                max={128}
                value={diskGb}
                onChange={(e) => setDiskGb(Number(e.target.value))}
                className="mt-1 block w-full rounded border border-white/10 bg-obsidian px-2.5 py-1.5 font-mono text-zinc-100"
              />
            </label>
            <label className="text-zinc-300">
              Min Host Headroom (MB)
              <input
                type="number"
                min={256}
                max={8192}
                step={128}
                value={headroomMb}
                onChange={(e) => setHeadroomMb(Number(e.target.value))}
                className="mt-1 block w-full rounded border border-white/10 bg-obsidian px-2.5 py-1.5 font-mono text-zinc-100"
              />
            </label>
            <label className="text-zinc-300">
              Max Concurrent Heavy VMs
              <input
                type="number"
                min={1}
                max={4}
                value={maxConcurrent}
                onChange={(e) => setMaxConcurrent(Number(e.target.value))}
                className="mt-1 block w-full rounded border border-white/10 bg-obsidian px-2.5 py-1.5 font-mono text-zinc-100"
              />
            </label>
          </div>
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
