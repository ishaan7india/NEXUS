import type { ReactNode } from 'react';
import { AlertTriangle, Loader2, X } from 'lucide-react';

export function Panel({
  title,
  eyebrow,
  action,
  children,
  className = '',
}: {
  title?: string;
  eyebrow?: string;
  action?: ReactNode;
  children: ReactNode;
  className?: string;
}) {
  return (
    <div
      className={`rounded-xl border border-hairline bg-surface/90 shadow-[0_1px_0_rgba(255,255,255,0.03)_inset] ${className}`}
    >
      {(title || eyebrow || action) && (
        <div className="flex items-center justify-between border-b border-hairline px-5 py-3.5">
          <div>
            {eyebrow && (
              <p className="font-mono text-[10px] uppercase tracking-[0.16em] text-zinc-500">
                {eyebrow}
              </p>
            )}
            {title && (
              <h3 className="text-sm font-medium tracking-tight text-zinc-100">
                {title}
              </h3>
            )}
          </div>
          {action}
        </div>
      )}
      <div className="p-5">{children}</div>
    </div>
  );
}

export function StatTile({
  label,
  value,
  sublabel,
  tone = 'default',
}: {
  label: string;
  value: string;
  sublabel?: string;
  tone?: 'default' | 'accent' | 'warn' | 'muted';
}) {
  const color =
    tone === 'accent'
      ? 'text-accent'
      : tone === 'warn'
        ? 'text-amber-300'
        : tone === 'muted'
          ? 'text-zinc-400'
          : 'text-zinc-50';
  return (
    <div className="rounded-xl border border-hairline bg-surface/80 p-4">
      <p className="font-mono text-[10px] uppercase tracking-[0.16em] text-zinc-500">
        {label}
      </p>
      <p className={`mt-2 text-2xl font-semibold tracking-tight ${color}`}>
        {value}
      </p>
      {sublabel && (
        <p className="mt-1 truncate text-xs text-zinc-500" title={sublabel}>
          {sublabel}
        </p>
      )}
    </div>
  );
}

export function StateBadge({ state }: { state: string }) {
  const s = state.toLowerCase();
  const map: Record<string, { cls: string; dot: string }> = {
    booted: {
      cls: 'border-emerald-400/30 bg-emerald-400/10 text-emerald-300',
      dot: 'bg-emerald-400',
    },
    running: {
      cls: 'border-sky-400/30 bg-sky-400/10 text-sky-300',
      dot: 'bg-sky-400 animate-pulse',
    },
    starting: {
      cls: 'border-sky-400/30 bg-sky-400/10 text-sky-300',
      dot: 'bg-sky-400 animate-pulse',
    },
    stopping: {
      cls: 'border-amber-400/30 bg-amber-400/10 text-amber-300',
      dot: 'bg-amber-400 animate-pulse',
    },
    failed: {
      cls: 'border-rose-400/30 bg-rose-400/10 text-rose-300',
      dot: 'bg-rose-400',
    },
    stopped: {
      cls: 'border-white/10 bg-white/[0.04] text-zinc-400',
      dot: 'bg-zinc-500',
    },
    created: {
      cls: 'border-white/10 bg-white/[0.04] text-zinc-300',
      dot: 'bg-zinc-400',
    },
  };
  const style = map[s] ?? map.created;
  return (
    <span
      className={`inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 font-mono text-[10px] font-medium uppercase tracking-wider ${style.cls}`}
    >
      <span className={`h-1.5 w-1.5 rounded-full ${style.dot}`} />
      {state.toUpperCase()}
    </span>
  );
}

export function TagBadge({
  children,
  tone = 'neutral',
}: {
  children: ReactNode;
  tone?: 'neutral' | 'accent' | 'warn' | 'danger' | 'info';
}) {
  const cls = {
    neutral: 'border-white/10 bg-white/[0.04] text-zinc-300',
    accent: 'border-accent/30 bg-accent/10 text-accent',
    warn: 'border-amber-400/30 bg-amber-400/10 text-amber-300',
    danger: 'border-rose-400/30 bg-rose-400/10 text-rose-300',
    info: 'border-sky-400/30 bg-sky-400/10 text-sky-300',
  }[tone];
  return (
    <span
      className={`inline-flex items-center rounded-md border px-2 py-0.5 font-mono text-[10px] uppercase tracking-wider ${cls}`}
    >
      {children}
    </span>
  );
}

export function Button({
  children,
  onClick,
  variant = 'secondary',
  size = 'sm',
  disabled = false,
  loading = false,
  type = 'button',
  className = '',
}: {
  children: ReactNode;
  onClick?: () => void;
  variant?: 'primary' | 'secondary' | 'danger' | 'ghost';
  size?: 'xs' | 'sm' | 'md';
  disabled?: boolean;
  loading?: boolean;
  type?: 'button' | 'submit';
  className?: string;
}) {
  const vCls = {
    primary:
      'border border-accent/40 bg-accent/15 text-accent hover:bg-accent/25 disabled:opacity-40',
    secondary:
      'border border-white/10 bg-elevated text-zinc-200 hover:bg-white/[0.08] disabled:opacity-40',
    danger:
      'border border-rose-400/30 bg-rose-500/10 text-rose-300 hover:bg-rose-500/20 disabled:opacity-40',
    ghost:
      'border border-transparent bg-transparent text-zinc-400 hover:bg-white/[0.05] hover:text-zinc-100 disabled:opacity-40',
  }[variant];
  const sCls = {
    xs: 'px-2 py-1 text-[11px]',
    sm: 'px-3 py-1.5 text-xs',
    md: 'px-4 py-2 text-sm',
  }[size];
  return (
    <button
      type={type}
      onClick={onClick}
      disabled={disabled || loading}
      className={`inline-flex items-center justify-center gap-1.5 rounded-md font-medium transition-colors ${vCls} ${sCls} ${className}`}
    >
      {loading && <Loader2 className="h-3.5 w-3.5 animate-spin" />}
      {children}
    </button>
  );
}

export function ErrorBanner({
  message,
  onDismiss,
}: {
  message: string;
  onDismiss?: () => void;
}) {
  return (
    <div
      role="alert"
      className="flex items-start gap-2.5 rounded-lg border border-rose-400/30 bg-rose-500/10 px-4 py-3 text-xs text-rose-200"
    >
      <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0 text-rose-400" />
      <p className="flex-1 leading-relaxed">{message}</p>
      {onDismiss && (
        <button
          type="button"
          onClick={onDismiss}
          className="text-rose-300/70 hover:text-rose-200"
          aria-label="Dismiss error"
        >
          <X className="h-3.5 w-3.5" />
        </button>
      )}
    </div>
  );
}

export function LoadingState({ label = 'Loading live backend data…' }: { label?: string }) {
  return (
    <div className="flex items-center gap-2.5 rounded-xl border border-hairline bg-surface/60 px-5 py-8 text-xs text-zinc-400">
      <Loader2 className="h-4 w-4 animate-spin text-accent" />
      <span>{label}</span>
    </div>
  );
}

export function KeyValueRow({
  label,
  value,
  mono = false,
}: {
  label: string;
  value: ReactNode;
  mono?: boolean;
}) {
  return (
    <div className="flex items-start justify-between gap-4 border-b border-hairline py-2.5 last:border-b-0">
      <span className="shrink-0 text-xs text-zinc-500">{label}</span>
      <span
        className={`min-w-0 break-all text-right text-xs text-zinc-200 ${
          mono ? 'font-mono' : ''
        }`}
      >
        {value}
      </span>
    </div>
  );
}

export function ConfirmModal({
  title,
  description,
  confirmLabel = 'Confirm',
  danger = false,
  busy = false,
  extraContent,
  onConfirm,
  onCancel,
}: {
  title: string;
  description: string;
  confirmLabel?: string;
  danger?: boolean;
  busy?: boolean;
  extraContent?: ReactNode;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/75 p-4 backdrop-blur-sm">
      <div className="w-full max-w-md rounded-xl border border-white/10 bg-surface p-6 shadow-2xl">
        <h3 className="text-base font-semibold text-zinc-100">{title}</h3>
        <p className="mt-2 text-xs leading-relaxed text-zinc-400">{description}</p>
        {extraContent && <div className="mt-4">{extraContent}</div>}
        <div className="mt-6 flex items-center justify-end gap-2">
          <Button variant="secondary" onClick={onCancel} disabled={busy}>
            Cancel
          </Button>
          <Button
            variant={danger ? 'danger' : 'primary'}
            onClick={onConfirm}
            loading={busy}
          >
            {confirmLabel}
          </Button>
        </div>
      </div>
    </div>
  );
}
