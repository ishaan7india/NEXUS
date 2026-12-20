import { useState } from 'react';
import { Eye, Play, Plus, RefreshCw, Square, Terminal, Trash2 } from 'lucide-react';
import type { VmRecord } from '../lib/types';
import { Button, ConfirmModal, Panel, StateBadge, TagBadge } from '../components/Ui';

export function DevicesPage({
  vms,
  busyId,
  loading,
  onRefresh,
  onStart,
  onStop,
  onInspect,
  onOpenConsole,
  onDelete,
  onCreateNew,
}: {
  vms: VmRecord[];
  busyId: string | null;
  loading: boolean;
  onRefresh: () => void;
  onStart: (id: string) => void;
  onStop: (id: string) => void;
  onInspect: (id: string) => void;
  onOpenConsole: (id: string) => void;
  onDelete: (id: string, deleteDisk: boolean) => Promise<void>;
  onCreateNew: () => void;
}) {
  const [deleteTarget, setDeleteTarget] = useState<VmRecord | null>(null);
  const [deleteDisk, setDeleteDisk] = useState(false);
  const [deleting, setDeleting] = useState(false);

  const confirmDelete = async () => {
    if (!deleteTarget) return;
    setDeleting(true);
    try {
      await onDelete(deleteTarget.id, deleteDisk);
      setDeleteTarget(null);
      setDeleteDisk(false);
    } finally {
      setDeleting(false);
    }
  };

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <p className="font-mono text-[10px] uppercase tracking-[0.2em] text-zinc-500">
            Virtual Machine Fleet
          </p>
          <h2 className="mt-1 text-2xl font-semibold tracking-tight text-zinc-50">
            My Devices
          </h2>
          <p className="mt-1 text-xs text-zinc-400">
            Start, stop, inspect, monitor serial output, or safely remove QEMU virtual machines managed by NEXUS Core.
          </p>
        </div>
        <div className="flex items-center gap-2">
          <Button variant="secondary" onClick={onRefresh} loading={loading}>
            <RefreshCw className="h-3.5 w-3.5" /> Refresh
          </Button>
          <Button variant="primary" onClick={onCreateNew}>
            <Plus className="h-3.5 w-3.5" /> Create Device
          </Button>
        </div>
      </div>

      {vms.length === 0 ? (
        <Panel>
          <div className="py-10 text-center">
            <p className="text-sm font-medium text-zinc-200">No virtual machines found</p>
            <p className="mt-1 text-xs text-zinc-500">
              Create an ARM64 Alpine Linux VM to launch and inspect it from NEXUS Studio.
            </p>
            <Button variant="primary" className="mt-4" onClick={onCreateNew}>
              Create First Device
            </Button>
          </div>
        </Panel>
      ) : (
        <div className="grid gap-4 md:grid-cols-2">
          {vms.map((vm) => {
            const active = ['starting', 'running', 'booted', 'paused', 'stopping'].includes(
              vm.state.toLowerCase(),
            );
            const busy = busyId === vm.id;
            const osLabel = vm.iso_path?.toLowerCase().includes('alpine')
              ? 'Alpine Linux 3.25.1'
              : vm.kernel_path
                ? 'Custom Linux Kernel'
                : 'Unprovisioned OS';

            return (
              <div
                key={vm.id}
                className="flex flex-col justify-between rounded-xl border border-hairline bg-surface/90 p-5 transition-colors hover:border-white/15"
              >
                <div>
                  <div className="flex items-start justify-between gap-3">
                    <div className="min-w-0">
                      <h3 className="truncate text-base font-semibold tracking-tight text-zinc-50">
                        {vm.name}
                      </h3>
                      <p className="mt-0.5 font-mono text-[11px] text-zinc-500">
                        {vm.id}
                        {vm.pid ? ` · PID ${vm.pid}` : ''}
                      </p>
                    </div>
                    <StateBadge state={vm.state} />
                  </div>

                  <div className="mt-4 flex flex-wrap gap-1.5">
                    <TagBadge tone="info">QEMU</TagBadge>
                    <TagBadge tone="accent">{osLabel}</TagBadge>
                    <TagBadge>{vm.architecture}</TagBadge>
                    <TagBadge>{vm.machine_type}</TagBadge>
                    <TagBadge>{vm.acceleration}</TagBadge>
                  </div>

                  <div className="mt-4 grid grid-cols-3 gap-2 rounded-lg border border-hairline bg-obsidian/50 p-3 text-center">
                    <div>
                      <p className="font-mono text-[10px] uppercase text-zinc-500">CPU</p>
                      <p className="mt-0.5 text-sm font-medium text-zinc-100">{vm.vcpus} vCPU</p>
                    </div>
                    <div>
                      <p className="font-mono text-[10px] uppercase text-zinc-500">Memory</p>
                      <p className="mt-0.5 text-sm font-medium text-zinc-100">{vm.ram_mb} MB</p>
                    </div>
                    <div>
                      <p className="font-mono text-[10px] uppercase text-zinc-500">Storage</p>
                      <p className="mt-0.5 text-sm font-medium text-zinc-100">{vm.disk_gb} GB</p>
                    </div>
                  </div>

                  {vm.boot_evidence && (
                    <p className="mt-3 truncate font-mono text-[10px] text-emerald-300/90" title={vm.boot_evidence}>
                      Last boot proof: {vm.boot_evidence}
                    </p>
                  )}
                  {vm.last_error && (
                    <p className="mt-2 truncate font-mono text-[10px] text-rose-300" title={vm.last_error}>
                      Error: {vm.last_error}
                    </p>
                  )}
                </div>

                <div className="mt-5 flex flex-wrap items-center justify-between gap-2 border-t border-hairline pt-4">
                  <div className="flex items-center gap-2">
                    {!active ? (
                      <Button
                        variant="primary"
                        onClick={() => onStart(vm.id)}
                        loading={busy}
                      >
                        <Play className="h-3.5 w-3.5" /> Start
                      </Button>
                    ) : (
                      <Button
                        variant="danger"
                        onClick={() => onStop(vm.id)}
                        loading={busy}
                      >
                        <Square className="h-3.5 w-3.5" /> Stop
                      </Button>
                    )}
                    <Button variant="secondary" onClick={() => onOpenConsole(vm.id)}>
                      <Terminal className="h-3.5 w-3.5" /> Console
                    </Button>
                  </div>
                  <div className="flex items-center gap-1">
                    <Button variant="ghost" size="xs" onClick={() => onInspect(vm.id)}>
                      <Eye className="h-3.5 w-3.5" /> Details
                    </Button>
                    <Button
                      variant="ghost"
                      size="xs"
                      disabled={active}
                      onClick={() => {
                        setDeleteDisk(false);
                        setDeleteTarget(vm);
                      }}
                    >
                      <Trash2 className="h-3.5 w-3.5 text-rose-400" />
                    </Button>
                  </div>
                </div>
              </div>
            );
          })}
        </div>
      )}

      {deleteTarget && (
        <ConfirmModal
          title={`Delete "${deleteTarget.name}"?`}
          description={`This removes VM metadata (${deleteTarget.id}) from SQLite. Its QCOW2 disk image is preserved by default unless you explicitly opt in below.`}
          confirmLabel="Delete VM"
          danger
          busy={deleting}
          onConfirm={confirmDelete}
          onCancel={() => setDeleteTarget(null)}
          extraContent={
            deleteTarget.disk_path ? (
              <label className="flex cursor-pointer items-start gap-2.5 rounded-md border border-hairline bg-obsidian/60 p-3 text-xs text-zinc-300">
                <input
                  type="checkbox"
                  checked={deleteDisk}
                  onChange={(e) => setDeleteDisk(e.target.checked)}
                  className="mt-0.5 accent-rose-400"
                />
                <span>
                  Also permanently delete disk image{' '}
                  <code className="font-mono text-[10px] text-zinc-400">
                    {deleteTarget.disk_path}
                  </code>
                </span>
              </label>
            ) : null
          }
        />
      )}
    </div>
  );
}
