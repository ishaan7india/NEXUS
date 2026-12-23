import { useEffect, useState } from 'react';
import { ArrowLeft, ArrowRight, CheckCircle2 } from 'lucide-react';
import type {
  AlpineImageInfo,
  AndroidOverview,
  CreateNexusOsVmPayload,
  CreateVmPayload,
  NexusOsDiscoveryReport,
  SystemReport,
} from '../lib/types';
import { formatBytes } from '../lib/api';
import { Button, ErrorBanner, KeyValueRow, Panel, TagBadge } from '../components/Ui';

const STEPS = [
  'Operating System',
  'Architecture',
  'Hardware',
  'Storage',
  'Review',
  'Create',
];

export function CreateDevicePage({
  alpine,
  nexusOs,
  android,
  system,
  initialNexusOsVersion,
  onCreate,
  onCreateNexusOs,
  onOpenAndroid,
  onCancel,
}: {
  alpine: AlpineImageInfo | null;
  nexusOs: NexusOsDiscoveryReport | null;
  android: AndroidOverview | null;
  system: SystemReport | null;
  initialNexusOsVersion?: string | null;
  onCreate: (payload: CreateVmPayload) => Promise<void>;
  onCreateNexusOs: (payload: CreateNexusOsVmPayload) => Promise<void>;
  onOpenAndroid: () => void;
  onCancel: () => void;
}) {
  const validNexusReleases = (nexusOs?.images ?? []).filter(
    (img) => img.files_present && img.verified,
  );
  const latestNexusVersion =
    validNexusReleases.length > 0
      ? validNexusReleases[validNexusReleases.length - 1].manifest.version
      : '';
  const hasNexusOs = validNexusReleases.length > 0;
  const androidReady = Boolean(android?.sdk.ready_for_emulator);

  const [step, setStep] = useState(0);
  const [selectedOs, setSelectedOs] = useState<'nexus-os' | 'alpine-arm64'>(() => {
    if (initialNexusOsVersion) return 'nexus-os';
    if (hasNexusOs) return 'nexus-os';
    return 'alpine-arm64';
  });
  const [selectedNexusVersion, setSelectedNexusVersion] = useState<string>(
    initialNexusOsVersion || latestNexusVersion,
  );
  const [name, setName] = useState(() =>
    initialNexusOsVersion || hasNexusOs ? 'NEXUS-OS-DEV-01' : 'NEXUS-LINUX-02',
  );
  const [vcpus, setVcpus] = useState(2);
  const [ramMb, setRamMb] = useState(512);
  const [diskGb, setDiskGb] = useState(4);
  const [createDisk, setCreateDisk] = useState(true);
  const [enableNet, setEnableNet] = useState(true);
  const [submitting, setSubmitting] = useState(false);
  const [err, setErr] = useState<string | null>(null);

  useEffect(() => {
    if (initialNexusOsVersion) {
      setSelectedOs('nexus-os');
      setSelectedNexusVersion(initialNexusOsVersion);
      setStep(1);
    } else if (!selectedNexusVersion && latestNexusVersion) {
      setSelectedNexusVersion(latestNexusVersion);
    }
  }, [initialNexusOsVersion, latestNexusVersion, selectedNexusVersion]);

  const selectedNexusRelease =
    (nexusOs?.images ?? []).find((i) => i.manifest.version === selectedNexusVersion) ??
    validNexusReleases[validNexusReleases.length - 1] ??
    null;

  useEffect(() => {
    if (selectedOs === 'nexus-os' && selectedNexusRelease) {
      setVcpus(selectedNexusRelease.manifest.recommended_vcpus);
      setRamMb(selectedNexusRelease.manifest.recommended_ram_mb);
    }
  }, [selectedOs, selectedNexusRelease]);

  const canProceedOs =
    selectedOs === 'nexus-os'
      ? Boolean(selectedNexusRelease?.files_present && selectedNexusRelease?.verified)
      : Boolean(alpine?.ready);
  const maxSafeRam = 1024;
  const estOverhead = Math.max(128, Math.floor(ramMb / 4));
  const estTotal = ramMb + estOverhead;
  const projectedRemaining = system ? system.available_ram_mb - estTotal : null;

  const submit = async () => {
    setErr(null);
    if (!name.trim()) {
      setErr('Device name is required.');
      return;
    }
    setSubmitting(true);
    try {
      if (selectedOs === 'nexus-os') {
        if (!selectedNexusRelease) {
          throw new Error('No verified NEXUS OS release is selected.');
        }
        await onCreateNexusOs({
          name: name.trim(),
          version: selectedNexusRelease.manifest.version,
          vcpus,
          ram_mb: ramMb,
        });
      } else {
        if (!alpine?.ready || !alpine.kernel_path || !alpine.initrd_path || !alpine.iso_path) {
          throw new Error('Verified Alpine Linux 3.25.1 ARM64 image files were not found locally.');
        }
        await onCreate({
          name: name.trim(),
          architecture: 'arm64',
          machine_type: 'virt',
          cpu_model: 'cortex-a57',
          vcpus,
          ram_mb: ramMb,
          disk_gb: diskGb,
          disk_path: null,
          iso_path: alpine.iso_path,
          create_disk: createDisk,
          kernel_path: alpine.kernel_path,
          initrd_path: alpine.initrd_path,
          cmdline:
            'console=ttyAMA0 earlycon=pl011,0x9000000 modules=loop,squashfs,sd-mod,virtio_blk,virtio_net,isofs',
          display_backend: 'none',
          enable_user_network: enableNet,
          enable_serial_console: true,
        });
      }
    } catch (e) {
      setErr(e instanceof Error ? e.message : String(e));
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <div className="mx-auto max-w-3xl space-y-6">
      <div>
        <p className="font-mono text-[10px] uppercase tracking-[0.2em] text-zinc-500">
          Guided Provisioning · Step {step + 1} of {STEPS.length}
        </p>
        <h2 className="mt-1 text-2xl font-semibold tracking-tight text-zinc-50">
          Create Virtual Device
        </h2>
      </div>

      <div className="grid grid-cols-3 gap-2 sm:grid-cols-6">
        {STEPS.map((label, idx) => (
          <div
            key={label}
            className={`rounded-md border px-2 py-1.5 text-center font-mono text-[10px] uppercase tracking-wider ${
              idx === step
                ? 'border-accent/40 bg-accent/10 text-accent'
                : idx < step
                  ? 'border-emerald-400/20 bg-emerald-400/[0.06] text-emerald-300'
                  : 'border-hairline bg-surface/50 text-zinc-500'
            }`}
          >
            {idx + 1}. {label.split(' ')[0]}
          </div>
        ))}
      </div>

      {err && <ErrorBanner message={err} onDismiss={() => setErr(null)} />}

      <Panel title={STEPS[step]}>
        {step === 0 && (
          <div className="grid gap-3 sm:grid-cols-2">
            <button
              type="button"
              disabled={!hasNexusOs}
              onClick={() => {
                setSelectedOs('nexus-os');
                if (name === 'NEXUS-LINUX-02') setName('NEXUS-OS-DEV-01');
              }}
              className={`rounded-xl border p-4 text-left transition-colors ${
                selectedOs === 'nexus-os' && hasNexusOs
                  ? 'border-accent/50 bg-accent/[0.06]'
                  : !hasNexusOs
                    ? 'cursor-not-allowed border-hairline bg-obsidian/40 opacity-55'
                    : 'border-hairline bg-obsidian/60 hover:border-white/20'
              }`}
            >
              <div className="flex items-start justify-between gap-2">
                <span className="text-sm font-medium text-zinc-100">
                  NEXUS OS (ARM64)
                </span>
                <TagBadge tone={hasNexusOs ? 'accent' : 'warn'}>
                  {hasNexusOs ? `${validNexusReleases.length} RELEASE${validNexusReleases.length === 1 ? '' : 'S'}` : 'NO IMAGE'}
                </TagBadge>
              </div>
              <p className="mt-2 text-xs leading-relaxed text-zinc-400">
                Original Buildroot Linux distribution with writable ext4 persistence, PL011 serial, and SHA-256 verification before provisioning.
              </p>
            </button>

            <button
              type="button"
              disabled={!alpine?.ready}
              onClick={() => {
                setSelectedOs('alpine-arm64');
                if (name === 'NEXUS-OS-DEV-01') setName('NEXUS-LINUX-02');
              }}
              className={`rounded-xl border p-4 text-left transition-colors ${
                selectedOs === 'alpine-arm64' && alpine?.ready
                  ? 'border-accent/50 bg-accent/[0.06]'
                  : !alpine?.ready
                    ? 'cursor-not-allowed border-hairline bg-obsidian/40 opacity-55'
                    : 'border-hairline bg-obsidian/60 hover:border-white/20'
              }`}
            >
              <div className="flex items-start justify-between gap-2">
                <span className="text-sm font-medium text-zinc-100">
                  Alpine Linux {alpine?.version ?? '3.25.1'} (ARM64)
                </span>
                <TagBadge tone={alpine?.ready ? 'accent' : 'warn'}>
                  {alpine?.ready ? 'VERIFIED BOOTABLE' : 'IMAGE MISSING'}
                </TagBadge>
              </div>
              <p className="mt-2 text-xs leading-relaxed text-zinc-400">
                Tested QEMU ARM64 virt guest with OpenRC, PL011 serial, and verified local ISO.
              </p>
            </button>

            <button
              type="button"
              onClick={onOpenAndroid}
              className="rounded-xl border border-hairline bg-obsidian/60 p-4 text-left transition-colors hover:border-accent/40"
            >
              <div className="flex items-start justify-between gap-2">
                <span className="text-sm font-medium text-zinc-100">
                  Android (AVD / Emulator)
                </span>
                <TagBadge tone={androidReady ? 'accent' : 'info'}>
                  {androidReady ? 'READY · ANDROID TAB' : 'SETUP REQUIRED'}
                </TagBadge>
              </div>
              <p className="mt-2 text-xs leading-relaxed text-zinc-400">
                {androidReady
                  ? 'Official Android Emulator & ADB are installed. Click to manage or create AVDs on the Android page.'
                  : 'Android SDK setup is required before creating official x86_64 AVDs.'}
              </p>
            </button>

            <div className="cursor-not-allowed rounded-xl border border-hairline bg-obsidian/40 p-4 text-left opacity-55">
              <div className="flex items-start justify-between gap-2">
                <span className="text-sm font-medium text-zinc-100">
                  KaiOS / iOS Simulator
                </span>
                <TagBadge tone="neutral">MILESTONE 6 · PLANNED</TagBadge>
              </div>
              <p className="mt-2 text-xs leading-relaxed text-zinc-400">
                Development / UI simulators only (iOS is not genuine Apple OS execution). Scheduled for Milestone 6.
              </p>
            </div>
          </div>
        )}

        {step === 1 && (
          <div className="space-y-4">
            <div className="rounded-lg border border-accent/30 bg-accent/[0.05] p-4">
              <div className="flex items-center justify-between">
                <span className="text-sm font-medium text-zinc-100">
                  AArch64 / ARM64 (QEMU virt · Cortex-A57)
                </span>
                <TagBadge tone="accent">TCG Emulation</TagBadge>
              </div>
              <p className="mt-1.5 text-xs leading-relaxed text-zinc-400">
                WHPX on x86_64 Windows accelerates x86_64 guests only. ARM64 Linux guests run via QEMU TCG software CPU emulation.
              </p>
            </div>

            {selectedOs === 'nexus-os' && (
              <div>
                <label className="block text-xs font-medium text-zinc-300">
                  NEXUS OS Release
                </label>
                <div className="mt-2 space-y-2">
                  {(nexusOs?.images ?? []).map((img) => {
                    const usable = img.files_present && img.verified;
                    const chosen =
                      selectedNexusRelease?.manifest.version === img.manifest.version;
                    return (
                      <button
                        key={img.manifest.version}
                        type="button"
                        disabled={!usable}
                        onClick={() => setSelectedNexusVersion(img.manifest.version)}
                        className={`flex w-full items-center justify-between rounded-lg border px-3 py-2.5 text-left text-xs transition-colors ${
                          chosen
                            ? 'border-accent/50 bg-accent/10 text-zinc-100'
                            : !usable
                              ? 'cursor-not-allowed border-hairline bg-obsidian/40 text-zinc-500 opacity-60'
                              : 'border-hairline bg-obsidian/60 text-zinc-300 hover:border-white/20'
                        }`}
                      >
                        <div>
                          <span className="font-medium">
                            {img.manifest.os_name} {img.manifest.version} ({img.manifest.codename})
                          </span>
                          <span className="ml-2 font-mono text-[10px] text-zinc-500">
                            {img.manifest.kernel_version}
                            {img.manifest.build_profile ? ` · ${img.manifest.build_profile}` : ''}
                          </span>
                        </div>
                        <TagBadge
                          tone={
                            !usable
                              ? 'danger'
                              : img.checksums_checked
                                ? 'accent'
                                : 'info'
                          }
                        >
                          {!img.files_present
                            ? 'MISSING'
                            : !img.verified
                              ? 'INVALID'
                              : img.checksums_checked
                                ? 'SHA-256 OK'
                                : 'SIZE OK'}
                        </TagBadge>
                      </button>
                    );
                  })}
                </div>
              </div>
            )}

            <div>
              <label className="block text-xs font-medium text-zinc-300">
                Device Name
              </label>
              <input
                type="text"
                value={name}
                onChange={(e) => setName(e.target.value)}
                maxLength={80}
                placeholder={selectedOs === 'nexus-os' ? 'e.g. NEXUS-OS-DEV-01' : 'e.g. NEXUS-LINUX-02'}
                className="mt-1.5 w-full rounded-md border border-white/10 bg-obsidian px-3 py-2 text-sm text-zinc-100 focus:border-accent/50 focus:outline-none"
              />
            </div>
          </div>
        )}

        {step === 2 && (
          <div className="space-y-5">
            <div>
              <div className="flex justify-between text-xs">
                <span className="text-zinc-300">Virtual CPUs (vCPU)</span>
                <span className="font-mono text-accent">{vcpus} vCPU</span>
              </div>
              <input
                type="range"
                min={1}
                max={4}
                step={1}
                value={vcpus}
                onChange={(e) => setVcpus(Number(e.target.value))}
                className="mt-2 w-full accent-[#6ee7d2]"
              />
            </div>
            <div>
              <div className="flex justify-between text-xs">
                <span className="text-zinc-300">Guest RAM (safe ceiling: {maxSafeRam} MB)</span>
                <span className="font-mono text-accent">{ramMb} MB</span>
              </div>
              <input
                type="range"
                min={256}
                max={maxSafeRam}
                step={128}
                value={ramMb}
                onChange={(e) => setRamMb(Number(e.target.value))}
                className="mt-2 w-full accent-[#6ee7d2]"
              />
              <p className="mt-2 text-xs text-zinc-500">
                Estimated QEMU total: <span className="font-mono text-zinc-300">{estTotal} MB</span> ({ramMb} MB guest + {estOverhead} MB overhead).
                {projectedRemaining !== null && (
                  <>
                    {' '}
                    Projected free host RAM:{' '}
                    <span className={`font-mono ${projectedRemaining < 512 ? 'text-amber-300' : 'text-emerald-300'}`}>
                      {projectedRemaining} MB
                    </span>
                    .
                  </>
                )}
              </p>
            </div>
            {selectedOs === 'alpine-arm64' && (
              <label className="flex items-center gap-2.5 text-xs text-zinc-300">
                <input
                  type="checkbox"
                  checked={enableNet}
                  onChange={(e) => setEnableNet(e.target.checked)}
                  className="accent-[#6ee7d2]"
                />
                Enable QEMU user-mode networking (virtio-net-device)
              </label>
            )}
          </div>
        )}

        {step === 3 && (
          <div className="space-y-4">
            {selectedOs === 'nexus-os' && selectedNexusRelease ? (
              <div className="rounded-lg border border-hairline bg-obsidian/60 p-4 text-xs leading-relaxed text-zinc-300">
                <p className="font-medium text-zinc-100">
                  Dedicated Writable <code className="font-mono">ext4</code> Copy
                </p>
                <p className="mt-1.5 text-zinc-400">
                  NEXUS Core will verify the SHA-256 checksum of{' '}
                  <code className="font-mono text-zinc-200">
                    {selectedNexusRelease.manifest.artifacts.rootfs?.file ?? 'rootfs.ext4'}
                  </code>{' '}
                  ({formatBytes(selectedNexusRelease.manifest.artifacts.rootfs?.size_bytes)}), then copy it to a unique per-VM disk{' '}
                  <code className="font-mono text-zinc-200">images/&lt;vm-id&gt;.ext4</code>. The golden release image remains strictly immutable.
                </p>
              </div>
            ) : (
              <>
                <label className="flex items-center gap-2.5 text-xs text-zinc-300">
                  <input
                    type="checkbox"
                    checked={createDisk}
                    onChange={(e) => setCreateDisk(e.target.checked)}
                    className="accent-[#6ee7d2]"
                  />
                  Provision a thin-allocated QCOW2 disk image via <code className="font-mono text-zinc-200">qemu-img</code>
                </label>
                {createDisk && (
                  <div>
                    <div className="flex justify-between text-xs">
                      <span className="text-zinc-300">Virtual Disk Size (QCOW2)</span>
                      <span className="font-mono text-accent">{diskGb} GB</span>
                    </div>
                    <input
                      type="range"
                      min={1}
                      max={16}
                      step={1}
                      value={diskGb}
                      onChange={(e) => setDiskGb(Number(e.target.value))}
                      className="mt-2 w-full accent-[#6ee7d2]"
                    />
                    <p className="mt-1.5 text-xs text-zinc-500">
                      Stored in <code className="font-mono">N:\NEXUS\images\</code> (local NTFS, non-cloud-synced). Thin QCOW2 starts at ~192 KiB.
                    </p>
                  </div>
                )}
              </>
            )}
          </div>
        )}

        {step === 4 && (
          <div>
            <KeyValueRow label="Name" value={name} />
            <KeyValueRow
              label="Operating System"
              value={
                selectedOs === 'nexus-os' && selectedNexusRelease
                  ? `${selectedNexusRelease.manifest.os_name} ${selectedNexusRelease.manifest.version} (${selectedNexusRelease.manifest.codename})`
                  : `Alpine Linux ${alpine?.version ?? '3.25.1'} (aarch64 virt)`
              }
            />
            <KeyValueRow label="Architecture / Machine" value="arm64 / virt / cortex-a57" mono />
            <KeyValueRow label="Acceleration" value="tcg (software emulation)" mono />
            <KeyValueRow label="CPU / RAM" value={`${vcpus} vCPU · ${ramMb} MB RAM`} mono />
            <KeyValueRow
              label="Storage"
              value={
                selectedOs === 'nexus-os'
                  ? `Dedicated writable ext4 copy (${formatBytes(selectedNexusRelease?.manifest.artifacts.rootfs?.size_bytes)}); golden image immutable`
                  : createDisk
                    ? `${diskGb} GB thin QCOW2`
                    : 'No writable disk (live ISO only)'
              }
            />
            {selectedOs === 'nexus-os' && (
              <KeyValueRow
                label="Integrity Check"
                value="Full SHA-256 verification runs automatically before copying"
              />
            )}
            <KeyValueRow label="Serial Console" value="PL011 (ttyAMA0) + localhost serial socket" mono />
            <KeyValueRow
              label="Networking"
              value={selectedOs === 'nexus-os' || enableNet ? 'User-mode virtio-net' : 'Disabled'}
            />
          </div>
        )}

        {step === 5 && (
          <div className="space-y-4 py-4 text-center">
            <CheckCircle2 className="mx-auto h-10 w-10 text-accent" />
            <h3 className="text-base font-medium text-zinc-100">Ready to provision “{name}”</h3>
            <p className="mx-auto max-w-md text-xs text-zinc-400">
              {selectedOs === 'nexus-os'
                ? 'NEXUS Core will verify the selected release SHA-256 checksum, copy its rootfs to a dedicated writable ext4 disk, and register the VM in SQLite. This may take ~30s in debug builds.'
                : 'NEXUS Core will register the VM in SQLite, attach the verified Alpine 3.25.1 boot artifacts, and optionally create a new QCOW2 disk image.'}
            </p>
            <Button variant="primary" size="md" onClick={submit} loading={submitting}>
              Create Virtual Device
            </Button>
          </div>
        )}
      </Panel>

      <div className="flex items-center justify-between">
        <Button variant="ghost" onClick={step === 0 ? onCancel : () => setStep(step - 1)}>
          <ArrowLeft className="h-3.5 w-3.5" />
          {step === 0 ? 'Cancel' : 'Back'}
        </Button>
        {step < 5 && (
          <Button
            variant="primary"
            disabled={
              step === 0
                ? !canProceedOs
                : step === 1 && (!name.trim() || (selectedOs === 'nexus-os' && !selectedNexusRelease))
            }
            onClick={() => setStep(step + 1)}
          >
            Next <ArrowRight className="h-3.5 w-3.5" />
          </Button>
        )}
      </div>
    </div>
  );
}
