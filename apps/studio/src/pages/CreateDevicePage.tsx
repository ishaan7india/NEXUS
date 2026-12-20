import { useState } from 'react';
import { ArrowLeft, ArrowRight, CheckCircle2 } from 'lucide-react';
import type { AlpineImageInfo, CreateVmPayload, SystemReport } from '../lib/types';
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
  system,
  onCreate,
  onCancel,
}: {
  alpine: AlpineImageInfo | null;
  system: SystemReport | null;
  onCreate: (payload: CreateVmPayload) => Promise<void>;
  onCancel: () => void;
}) {
  const [step, setStep] = useState(0);
  const [selectedOs, setSelectedOs] = useState<'alpine-arm64' | 'android' | 'kaios' | 'ios'>('alpine-arm64');
  const [name, setName] = useState('NEXUS-LINUX-02');
  const [vcpus, setVcpus] = useState(2);
  const [ramMb, setRamMb] = useState(512);
  const [diskGb, setDiskGb] = useState(4);
  const [createDisk, setCreateDisk] = useState(true);
  const [enableNet, setEnableNet] = useState(true);
  const [submitting, setSubmitting] = useState(false);
  const [err, setErr] = useState<string | null>(null);

  const canProceedOs = selectedOs === 'alpine-arm64' && Boolean(alpine?.ready);
  const maxSafeRam = 1024;
  const estOverhead = Math.max(128, Math.floor(ramMb / 4));
  const estTotal = ramMb + estOverhead;
  const projectedRemaining = system ? system.available_ram_mb - estTotal : null;

  const submit = async () => {
    setErr(null);
    if (!alpine?.ready || !alpine.kernel_path || !alpine.initrd_path || !alpine.iso_path) {
      setErr('Verified Alpine Linux 3.25.1 ARM64 image files were not found locally.');
      return;
    }
    if (!name.trim()) {
      setErr('Device name is required.');
      return;
    }
    setSubmitting(true);
    try {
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
            {[
              {
                id: 'alpine-arm64' as const,
                title: 'Alpine Linux 3.25.1 (ARM64)',
                badge: alpine?.ready ? 'VERIFIED BOOTABLE' : 'IMAGE MISSING',
                tone: alpine?.ready ? ('accent' as const) : ('warn' as const),
                desc: 'Tested QEMU ARM64 virt guest with OpenRC, PL011 serial, and verified local ISO.',
                disabled: !alpine?.ready,
              },
              {
                id: 'android' as const,
                title: 'Android (AVD / Emulator)',
                badge: 'MILESTONE 4 · NOT READY',
                tone: 'neutral' as const,
                desc: 'Android SDK, Emulator, and ADB are not yet integrated or installed on this host.',
                disabled: true,
              },
              {
                id: 'kaios' as const,
                title: 'KaiOS',
                badge: 'MILESTONE 6 · SIMULATOR',
                tone: 'neutral' as const,
                desc: 'Feature-phone development simulator scheduled for Milestone 6.',
                disabled: true,
              },
              {
                id: 'ios' as const,
                title: 'iOS Simulator',
                badge: 'UI SIMULATOR ONLY',
                tone: 'neutral' as const,
                desc: 'Not genuine iOS execution (Apple licensing). UI preview scheduled for Milestone 6.',
                disabled: true,
              },
            ].map((item) => (
              <button
                key={item.id}
                type="button"
                disabled={item.disabled}
                onClick={() => setSelectedOs(item.id)}
                className={`rounded-xl border p-4 text-left transition-colors ${
                  selectedOs === item.id && !item.disabled
                    ? 'border-accent/50 bg-accent/[0.06]'
                    : item.disabled
                      ? 'cursor-not-allowed border-hairline bg-obsidian/40 opacity-55'
                      : 'border-hairline bg-obsidian/60 hover:border-white/20'
                }`}
              >
                <div className="flex items-start justify-between gap-2">
                  <span className="text-sm font-medium text-zinc-100">{item.title}</span>
                  <TagBadge tone={item.tone}>{item.badge}</TagBadge>
                </div>
                <p className="mt-2 text-xs leading-relaxed text-zinc-400">{item.desc}</p>
              </button>
            ))}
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
                WHPX on x86_64 Windows accelerates x86_64 guests only. ARM64 Linux guests run accurately via QEMU TCG software CPU emulation.
              </p>
            </div>
            <div>
              <label className="block text-xs font-medium text-zinc-300">
                Device Name
              </label>
              <input
                type="text"
                value={name}
                onChange={(e) => setName(e.target.value)}
                maxLength={80}
                placeholder="e.g. NEXUS-LINUX-02"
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
            <label className="flex items-center gap-2.5 text-xs text-zinc-300">
              <input
                type="checkbox"
                checked={enableNet}
                onChange={(e) => setEnableNet(e.target.checked)}
                className="accent-[#6ee7d2]"
              />
              Enable QEMU user-mode networking (virtio-net-device)
            </label>
          </div>
        )}

        {step === 3 && (
          <div className="space-y-4">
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
          </div>
        )}

        {step === 4 && (
          <div>
            <KeyValueRow label="Name" value={name} />
            <KeyValueRow label="Operating System" value="Alpine Linux 3.25.1 (aarch64 virt)" />
            <KeyValueRow label="Architecture / Machine" value="arm64 / virt / cortex-a57" mono />
            <KeyValueRow label="Acceleration" value="tcg (software emulation)" mono />
            <KeyValueRow label="CPU / RAM" value={`${vcpus} vCPU · ${ramMb} MB RAM`} mono />
            <KeyValueRow
              label="Storage"
              value={createDisk ? `${diskGb} GB thin QCOW2` : 'No writable disk (live ISO only)'}
            />
            <KeyValueRow label="Serial Console" value="PL011 (ttyAMA0) read-only log" mono />
            <KeyValueRow label="Networking" value={enableNet ? 'User-mode virtio-net' : 'Disabled'} />
          </div>
        )}

        {step === 5 && (
          <div className="space-y-4 py-4 text-center">
            <CheckCircle2 className="mx-auto h-10 w-10 text-accent" />
            <h3 className="text-base font-medium text-zinc-100">Ready to provision “{name}”</h3>
            <p className="mx-auto max-w-md text-xs text-zinc-400">
              NEXUS Core will register the VM in SQLite, attach the verified Alpine 3.25.1 boot artifacts, and optionally create a new QCOW2 disk image.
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
            disabled={step === 0 ? !canProceedOs : step === 1 && !name.trim()}
            onClick={() => setStep(step + 1)}
          >
            Next <ArrowRight className="h-3.5 w-3.5" />
          </Button>
        )}
      </div>
    </div>
  );
}
