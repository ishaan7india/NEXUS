import type { AlpineImageInfo, OsEntry } from '../lib/types';
import { formatBytes } from '../lib/api';
import { KeyValueRow, Panel, TagBadge } from '../components/Ui';

export function OsLibraryPage({
  osCatalog,
  alpine,
}: {
  osCatalog: OsEntry[];
  alpine: AlpineImageInfo | null;
}) {
  return (
    <div className="space-y-6">
      <div>
        <p className="font-mono text-[10px] uppercase tracking-[0.2em] text-zinc-500">
          Platform Registry
        </p>
        <h2 className="mt-1 text-2xl font-semibold tracking-tight text-zinc-50">
          Operating Systems
        </h2>
        <p className="mt-1 text-xs text-zinc-400">
          NEXUS strictly distinguishes genuine bootable operating systems from setup-required runtimes and UI simulators.
        </p>
      </div>

      <Panel
        eyebrow="Verified Guest · Milestone 2"
        title={`Alpine Linux ${alpine?.version ?? '3.25.1'} (ARM64 virt)`}
        action={
          <TagBadge tone={alpine?.ready ? 'accent' : 'warn'}>
            {alpine?.ready ? 'TESTED & BOOTABLE' : 'NOT PRESENT'}
          </TagBadge>
        }
      >
        <p className="mb-4 text-xs leading-relaxed text-zinc-400">
          Official Alpine Linux ARM64 virtual-optimized image verified via SHA-256 checksum. Boots on QEMU <code className="font-mono text-zinc-200">virt</code> (<code className="font-mono text-zinc-200">cortex-a57</code>, <code className="font-mono text-zinc-200">tcg</code>) to OpenRC userspace (<code className="font-mono text-zinc-200">localhost login:</code>).
        </p>
        <KeyValueRow label="ISO Image" value={alpine?.iso_path ? `${alpine.iso_path} (${formatBytes(alpine.iso_bytes)})` : 'Missing'} mono />
        <KeyValueRow label="Kernel (vmlinuz-virt)" value={alpine?.kernel_path ? `${alpine.kernel_path} (${formatBytes(alpine.kernel_bytes)})` : 'Missing'} mono />
        <KeyValueRow label="Initramfs (initramfs-virt)" value={alpine?.initrd_path ? `${alpine.initrd_path} (${formatBytes(alpine.initrd_bytes)})` : 'Missing'} mono />
        <KeyValueRow label="Modloop (modloop-virt)" value={alpine?.modloop_path ? `${alpine.modloop_path} (${formatBytes(alpine.modloop_bytes)})` : 'Missing'} mono />
      </Panel>

      <div className="grid gap-4 md:grid-cols-2">
        {osCatalog.map((os) => {
          const badge = !os.genuine_os_execution
            ? { label: 'SIMULATOR ONLY', tone: 'warn' as const }
            : os.os_type === 'android'
              ? {
                  label: os.available_locally ? 'SDK DETECTED · M4 PLANNED' : 'REQUIRES SETUP · M4',
                  tone: 'info' as const,
                }
              : {
                  label: os.available_locally ? 'RUNTIME READY · M5 OS PLANNED' : 'PLANNED',
                  tone: os.available_locally ? ('accent' as const) : ('neutral' as const),
                };

          return (
            <Panel
              key={os.os_type}
              eyebrow={`${os.execution_mode.replace(/_/g, ' ')} · ${os.default_architecture}`}
              title={os.display_name}
              action={<TagBadge tone={badge.tone}>{badge.label}</TagBadge>}
            >
              <p className="text-xs leading-relaxed text-zinc-400">{os.notes}</p>
              <div className="mt-4">
                <KeyValueRow
                  label="Genuine OS Execution"
                  value={os.genuine_os_execution ? 'Yes (when runtime installed)' : 'No — simulator only'}
                />
                <KeyValueRow label="Implementation Status" value={os.implementation_status} mono />
                <KeyValueRow
                  label="Detected Path"
                  value={os.detected_path ?? 'Not detected'}
                  mono
                />
              </div>
            </Panel>
          );
        })}
      </div>
    </div>
  );
}
