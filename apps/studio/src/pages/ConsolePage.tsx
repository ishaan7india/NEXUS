import { useEffect, useRef, useState } from 'react';
import { Copy, RefreshCw, Trash2 } from 'lucide-react';
import type { VmRecord } from '../lib/types';
import { Button, ConfirmModal, Panel, StateBadge, TagBadge } from '../components/Ui';

export function ConsolePage({
  vms,
  selectedVmId,
  logs,
  autoFollow,
  onSelectVm,
  onRefreshLogs,
  onClearLogs,
}: {
  vms: VmRecord[];
  selectedVmId: string | null;
  logs: string[];
  autoFollow: boolean;
  onSelectVm: (id: string) => void;
  onRefreshLogs: () => void;
  onClearLogs: () => Promise<void>;
}) {
  const [clearOpen, setClearOpen] = useState(false);
  const [clearing, setClearing] = useState(false);
  const [copied, setCopied] = useState(false);
  const bottomRef = useRef<HTMLDivElement | null>(null);
  const selectedVm = vms.find((v) => v.id === selectedVmId) ?? null;

  useEffect(() => {
    if (autoFollow) {
      bottomRef.current?.scrollIntoView({ behavior: 'smooth' });
    }
  }, [logs, autoFollow]);

  const copyLogs = async () => {
    try {
      await navigator.clipboard.writeText(logs.join('\n'));
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
    } catch {
      // Clipboard API may be restricted; silently ignore
    }
  };

  const confirmClear = async () => {
    setClearing(true);
    try {
      await onClearLogs();
      setClearOpen(false);
    } finally {
      setClearing(false);
    }
  };

  return (
    <div className="flex h-full flex-col gap-5">
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <p className="font-mono text-[10px] uppercase tracking-[0.2em] text-zinc-500">
            PL011 Serial Output
          </p>
          <h2 className="mt-1 text-2xl font-semibold tracking-tight text-zinc-50">
            Serial Console
          </h2>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <select
            value={selectedVmId ?? ''}
            onChange={(e) => onSelectVm(e.target.value)}
            aria-label="Select virtual machine"
            className="rounded-md border border-white/10 bg-surface px-3 py-1.5 font-mono text-xs text-zinc-100 focus:border-accent/50 focus:outline-none"
          >
            {vms.length === 0 && <option value="">No VMs available</option>}
            {vms.map((vm) => (
              <option key={vm.id} value={vm.id}>
                {vm.name} ({vm.id})
              </option>
            ))}
          </select>
          <Button variant="secondary" onClick={onRefreshLogs} disabled={!selectedVmId}>
            <RefreshCw className="h-3.5 w-3.5" /> Refresh
          </Button>
          <Button variant="secondary" onClick={copyLogs} disabled={logs.length === 0}>
            <Copy className="h-3.5 w-3.5" /> {copied ? 'Copied' : 'Copy'}
          </Button>
          <Button
            variant="danger"
            onClick={() => setClearOpen(true)}
            disabled={!selectedVmId || logs.length === 0}
          >
            <Trash2 className="h-3.5 w-3.5" /> Clear
          </Button>
        </div>
      </div>

      <div className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-amber-400/20 bg-amber-400/[0.06] px-4 py-2.5 text-xs text-amber-200">
        <span>
          <strong>Read-only serial stream:</strong> displays live output from{' '}
          <code className="font-mono">{selectedVm?.serial_log_path ?? 'logs/<vm-id>-serial.log'}</code>. Interactive UART keyboard input (stdin injection) is not yet implemented.
        </span>
        {selectedVm && (
          <div className="flex items-center gap-2">
            <TagBadge tone={autoFollow ? 'accent' : 'neutral'}>
              {autoFollow ? 'Auto-polling' : 'Manual'}
            </TagBadge>
            <StateBadge state={selectedVm.state} />
          </div>
        )}
      </div>

      <Panel className="flex min-h-[420px] flex-1 flex-col overflow-hidden" >
        <div className="max-h-[58vh] flex-1 overflow-auto rounded-lg border border-hairline bg-[#05070a] p-4 font-mono text-[11.5px] leading-5 text-zinc-200">
          {logs.length === 0 ? (
            <p className="text-zinc-500">
              {selectedVm
                ? '(no serial output captured yet — start the VM to stream live boot logs)'
                : '(select a virtual machine above)'}
            </p>
          ) : (
            logs.map((line, i) => (
              <div
                key={`${i}-${line.slice(0, 12)}`}
                className={
                  line.includes('Welcome to Alpine') || line.includes('login:')
                    ? 'text-emerald-300'
                    : line.toLowerCase().includes('error') || line.toLowerCase().includes('failed')
                      ? 'text-rose-300'
                      : 'text-zinc-200'
                }
              >
                {line || '\u00A0'}
              </div>
            ))
          )}
          <div ref={bottomRef} />
        </div>
      </Panel>

      {clearOpen && selectedVm && (
        <ConfirmModal
          title="Clear serial console log?"
          description={`This empties ${selectedVm.serial_log_path ?? 'the serial log file'} on disk. The VM configuration and QCOW2 disk image are untouched.`}
          confirmLabel="Clear Log"
          danger
          busy={clearing}
          onConfirm={confirmClear}
          onCancel={() => setClearOpen(false)}
        />
      )}
    </div>
  );
}
