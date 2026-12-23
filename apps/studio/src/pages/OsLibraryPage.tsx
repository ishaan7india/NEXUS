import { useState } from 'react';
import { AlertTriangle, Plus, ShieldCheck } from 'lucide-react';
import type {
  AlpineImageInfo,
  DiscoveredNexusOsImage,
  NexusOsDiscoveryReport,
  OsEntry,
} from '../lib/types';
import { formatBytes } from '../lib/api';
import { Button, ErrorBanner, KeyValueRow, Panel, TagBadge } from '../components/Ui';

function releaseBadge(img: DiscoveredNexusOsImage): {
  label: string;
  tone: 'accent' | 'info' | 'warn' | 'danger';
} {
  if (!img.files_present) {
    return { label: 'MISSING ARTIFACTS', tone: 'danger' };
  }
  if (!img.verified) {
    return { label: 'INTEGRITY FAILED', tone: 'danger' };
  }
  if (img.checksums_checked) {
    return { label: 'SHA-256 VERIFIED', tone: 'accent' };
  }
  return { label: 'SIZE OK · UNVERIFIED', tone: 'info' };
}

export function OsLibraryPage({
  osCatalog,
  alpine,
  nexusOs,
  onVerifyNexusOs,
  onCreateNexusOsVm,
}: {
  osCatalog: OsEntry[];
  alpine: AlpineImageInfo | null;
  nexusOs: NexusOsDiscoveryReport | null;
  onVerifyNexusOs: (version: string) => Promise<void>;
  onCreateNexusOsVm: (version: string) => void;
}) {
  const [verifyingVersion, setVerifyingVersion] = useState<string | null>(null);
  const [verifyError, setVerifyError] = useState<string | null>(null);

  const handleVerify = async (version: string) => {
    setVerifyError(null);
    setVerifyingVersion(version);
    try {
      await onVerifyNexusOs(version);
    } catch (e) {
      setVerifyError(e instanceof Error ? e.message : String(e));
    } finally {
      setVerifyingVersion(null);
    }
  };

  const releases = nexusOs?.images ?? [];
  const invalidReleases = nexusOs?.invalid_releases ?? [];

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
          NEXUS strictly distinguishes genuine bootable operating systems, verified manifest releases, setup-required runtimes, and UI simulators.
        </p>
      </div>

      {verifyError && (
        <ErrorBanner message={verifyError} onDismiss={() => setVerifyError(null)} />
      )}

      <Panel
        eyebrow="Original Mobile OS · Milestones 5.2 / 5.3"
        title="NEXUS OS Releases"
        action={
          <TagBadge tone={releases.some((r) => r.verified) ? 'accent' : 'warn'}>
            {releases.length} Manifest{releases.length === 1 ? '' : 's'}
            {invalidReleases.length > 0 ? ` · ${invalidReleases.length} Invalid` : ''}
          </TagBadge>
        }
      >
        <p className="mb-4 text-xs leading-relaxed text-zinc-400">
          Independently built Buildroot ARM64 Linux distributions discovered from{' '}
          <code className="font-mono text-zinc-200">images/nexus-os/&lt;version&gt;/manifest.json</code>.
          Golden images stay immutable; each VM receives a dedicated writable <code className="font-mono text-zinc-200">ext4</code> copy.
        </p>

        {releases.length === 0 ? (
          <p className="rounded-lg border border-hairline bg-obsidian/50 px-4 py-3 text-xs text-zinc-500">
            No valid NEXUS OS manifest releases were found in <code className="font-mono">images/nexus-os/</code>.
          </p>
        ) : (
          <div className="space-y-4">
            {releases.map((img) => {
              const m = img.manifest;
              const badge = releaseBadge(img);
              const kernelArt = m.artifacts.kernel;
              const rootfsArt = m.artifacts.rootfs;
              const verifying = verifyingVersion === m.version;
              const canCreate = img.files_present && img.verified;

              return (
                <div
                  key={`${m.os_id}-${m.version}`}
                  className="rounded-xl border border-hairline bg-obsidian/60 p-4"
                >
                  <div className="flex flex-wrap items-start justify-between gap-3">
                    <div>
                      <div className="flex flex-wrap items-center gap-2">
                        <h3 className="text-sm font-semibold text-zinc-50">
                          {m.os_name} {m.version}{' '}
                          <span className="font-normal text-zinc-400">({m.codename})</span>
                        </h3>
                        <TagBadge tone={badge.tone}>{badge.label}</TagBadge>
                        {m.build_profile && (
                          <TagBadge tone={m.build_profile === 'standard' ? 'accent' : 'warn'}>
                            {m.build_profile}
                          </TagBadge>
                        )}
                      </div>
                      <p className="mt-1 font-mono text-[10px] text-zinc-500">
                        {m.milestone} · {m.architecture} / {m.machine_type} ({m.cpu_model}) · kernel {m.kernel_version}
                      </p>
                    </div>
                    <div className="flex items-center gap-2">
                      <Button
                        variant="secondary"
                        size="xs"
                        loading={verifying}
                        onClick={() => void handleVerify(m.version)}
                      >
                        <ShieldCheck className="h-3.5 w-3.5" />
                        Verify SHA-256
                      </Button>
                      <Button
                        variant="primary"
                        size="xs"
                        disabled={!canCreate}
                        onClick={() => onCreateNexusOsVm(m.version)}
                      >
                        <Plus className="h-3.5 w-3.5" />
                        Create VM
                      </Button>
                    </div>
                  </div>

                  {img.verification_error && (
                    <div className="mt-3 flex items-start gap-2 rounded-md border border-rose-400/25 bg-rose-400/[0.08] px-3 py-2 text-xs text-rose-200">
                      <AlertTriangle className="mt-0.5 h-3.5 w-3.5 shrink-0" />
                      <span>{img.verification_error}</span>
                    </div>
                  )}

                  <div className="mt-3">
                    <KeyValueRow
                      label="Kernel Artifact"
                      value={
                        kernelArt
                          ? `${kernelArt.file} (${formatBytes(kernelArt.size_bytes)})`
                          : 'Missing'
                      }
                      mono
                    />
                    <KeyValueRow
                      label="Rootfs Artifact"
                      value={
                        rootfsArt
                          ? `${rootfsArt.file} (${formatBytes(rootfsArt.size_bytes)}, ${m.rootfs_format})`
                          : 'Missing'
                      }
                      mono
                    />
                    <KeyValueRow
                      label="Auth / Security"
                      value={
                        m.root_auth
                          ? `root: ${m.root_auth} · user: ${m.non_root_user ?? '—'} · SSH: ${m.ssh_enabled ? 'enabled' : 'disabled'}`
                          : 'Legacy M5.2 development build (no auth metadata in manifest)'
                      }
                      mono
                    />
                    {m.persistent_log_dir && (
                      <KeyValueRow
                        label="Persistent Logs"
                        value={m.persistent_log_dir}
                        mono
                      />
                    )}
                    {m.services && m.services.length > 0 && (
                      <KeyValueRow
                        label="Core Services"
                        value={m.services.join(', ')}
                        mono
                      />
                    )}
                    <KeyValueRow
                      label="Defaults"
                      value={`${m.recommended_vcpus} vCPU · ${m.recommended_ram_mb} MB RAM`}
                      mono
                    />
                    <KeyValueRow label="Manifest Path" value={img.manifest_path} mono />
                  </div>
                </div>
              );
            })}
          </div>
        )}

        {invalidReleases.length > 0 && (
          <div className="mt-4 space-y-2 rounded-lg border border-amber-400/25 bg-amber-400/[0.06] p-3">
            <p className="font-mono text-[10px] uppercase tracking-wider text-amber-300">
              Invalid or Unreadable Release Directories
            </p>
            {invalidReleases.map((bad) => (
              <div key={bad.path} className="text-xs text-amber-100">
                <span className="font-mono text-amber-200">{bad.dir_name}</span>: {bad.error}
              </div>
            ))}
          </div>
        )}
      </Panel>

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
          Official Alpine Linux ARM64 virtual-optimized image verified via SHA-256 checksum. Boots on QEMU{' '}
          <code className="font-mono text-zinc-200">virt</code> (
          <code className="font-mono text-zinc-200">cortex-a57</code>,{' '}
          <code className="font-mono text-zinc-200">tcg</code>) to OpenRC userspace (
          <code className="font-mono text-zinc-200">localhost login:</code>).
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
              ? os.available_locally
                ? { label: 'TESTED · ANDROID TAB', tone: 'accent' as const }
                : { label: 'REQUIRES SETUP · M4', tone: 'info' as const }
              : os.available_locally
                ? {
                    label: `BOOTABLE · ${os.installed_versions.length} RELEASE${os.installed_versions.length === 1 ? '' : 'S'}`,
                    tone: 'accent' as const,
                  }
                : { label: 'IMAGE OR QEMU MISSING', tone: 'warn' as const };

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
                  value={os.genuine_os_execution ? 'Yes (native / official runtime)' : 'No — simulator only'}
                />
                <KeyValueRow label="Implementation Status" value={os.implementation_status} mono />
                <KeyValueRow
                  label="Installed Versions"
                  value={
                    os.installed_versions.length > 0
                      ? os.installed_versions.join(', ')
                      : 'None detected'
                  }
                  mono
                />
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
