import { useEffect, useRef, useState } from 'react';
import { Copy, RefreshCw, Send, Trash2 } from 'lucide-react';
import type { VmRecord } from '../lib/types';
import { Button, ConfirmModal, ErrorBanner, Panel, StateBadge, TagBadge } from '../components/Ui';

export function ConsolePage({
  vms,
  selectedVmId,
  logs,
  autoFollow,
  onSelectVm,
  onRefreshLogs,
  onClearLogs,
  onSendCommand,
}: {
  vms: VmRecord[];
  selectedVmId: string | null;
  logs: string[];
  autoFollow: boolean;
  onSelectVm: (id: string) => void;
  onRefreshLogs: () => void;
  onClearLogs: () => Promise<void>;
  onSendCommand: (vmId: string, command: string) => Promise<string>;
}) {
  const [clearOpen, setClearOpen] = useState(false);
  const [clearing, setClearing] = useState(false);
  const [copied, setCopied] = useState(false);
  const [command, setCommand] = useState('');
  const [sending, setSending] = useState(false);
  const [cmdErr, setCmdErr] = useState<string | null>(null);
  const bottomRef = useRef<HTMLDivElement | null>(null);
  const selectedVm = vms.find((v) => v.id === selectedVmId) ?? null;
  const active = Boolean(
    selectedVm &&
      ['running', 'booted'].includes(selectedVm.state.toLowerCase()),
  );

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
      // Clipboard API may be restricted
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

  const sendCommand = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!selectedVmId || !command.trim()) return;
    setCmdErr(null);
    setSending(true);
    try {
      await onSendCommand(selectedVmId, command);
      setCommand('');
      onRefreshLogs();
    } catch (err) {
      setCmdErr(err instanceof Error ? err.message : String(err));
    } finally {
      setSending(false);
    }
  };

  return (
    <div className="flex h-full flex-col gap-5">
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <p className="font-mono text-[10px] uppercase tracking-[0.2em] text-zinc-500">
            PL011 Serial Output &amp; Command Dispatch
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
          <strong>Privacy notice:</strong> Never enter passwords in the command box below — use a private no-echo terminal attached to the VM&apos;s localhost <code className="font-mono">serial_port</code> for interactive password logins. ISO-backed VMs (Alpine) are log-tail only.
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

      {cmdErr && <ErrorBanner message={cmdErr} onDismiss={() => setCmdErr(null)} />}

      <Panel className="flex min-h-[380px] flex-1 flex-col overflow-hidden">
        <div className="max-h-[52vh] flex-1 overflow-auto rounded-lg border border-hairline bg-[#05070a] p-4 font-mono text-[11.5px] leading-5 text-zinc-200">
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
                  line.includes('Welcome to Alpine') ||
                  line.includes('NEXUS_OS_BOOT_COMPLETE') ||
                  line.includes('login:')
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

        <form onSubmit={(e) => void sendCommand(e)} className="mt-3 flex gap-2">
          <input
            type="text"
            value={command}
            onChange={(e) => setCommand(e.target.value)}
            disabled={!active || sending}
            placeholder={
              active
                ? 'Send non-secret command to running VM serial socket (e.g. nexus-info)'
                : 'Start a NEXUS OS VM to send commands over serial socket'
            }
            className="flex-1 rounded-md border border-white/10 bg-obsidian px-3 py-2 font-mono text-xs text-zinc-100 placeholder:text-zinc-600 focus:border-accent/50 focus:outline-none disabled:opacity-50"
          />
          <Button
            type="submit"
            variant="primary"
            disabled={!active || !command.trim()}
            loading={sending}
          >
            <Send className="h-3.5 w-3.5" /> Send
          </Button>
        </form>
      </Panel>

      {clearOpen && selectedVm && (
        <ConfirmModal
          title="Clear serial console log?"
          description={`This empties ${selectedVm.serial_log_path ?? 'the serial log file'} on disk. The VM configuration and virtual disk image are untouched.`}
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
