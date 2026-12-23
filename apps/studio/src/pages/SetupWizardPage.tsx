import { CheckCircle2, AlertCircle, RefreshCw, ArrowRight } from 'lucide-react';
import type { FirstRunReport } from '../lib/types';
import { Button, LoadingState, Panel, TagBadge } from '../components/Ui';

export function SetupWizardPage({
  report,
  loading,
  completing,
  onRecheck,
  onComplete,
}: {
  report: FirstRunReport | null;
  loading: boolean;
  completing: boolean;
  onRecheck: () => void;
  onComplete: () => Promise<void>;
}) {
  if (loading && !report) {
    return <LoadingState label="Inspecting host hardware, QEMU, Android SDK, WSL2, and workspace permissions…" />;
  }

  const requiredOk =
    report?.items.filter((i) => i.required).every((i) => i.installed) ?? false;

  return (
    <div className="mx-auto max-w-3xl space-y-6">
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <p className="font-mono text-[10px] uppercase tracking-[0.2em] text-accent">
            NEXUS Studio v1.1 · First-Run Setup Diagnostics
          </p>
          <h2 className="mt-1 text-2xl font-semibold tracking-tight text-zinc-50">
            Environment Readiness
          </h2>
          <p className="mt-1 text-xs text-zinc-400">
            No dependencies are downloaded automatically. Optional runtimes can remain unconfigured and be added anytime.
          </p>
        </div>
        <Button variant="secondary" onClick={onRecheck} loading={loading}>
          <RefreshCw className="h-3.5 w-3.5" /> Re-run Checks
        </Button>
      </div>

      {report && (
        <Panel
          eyebrow="Workspace"
          title={report.workspace_root}
          action={
            <TagBadge tone={report.is_subst_mapped ? 'info' : 'accent'}>
              {report.is_subst_mapped ? `subst → ${report.resolved_backing_path}` : 'Direct Path'}
            </TagBadge>
          }
        >
          <div className="divide-y divide-hairline">
            {report.items.map((item) => (
              <div key={item.id} className="py-3 first:pt-0 last:pb-0">
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="flex items-center gap-2.5">
                    {item.installed ? (
                      <CheckCircle2 className="h-4 w-4 shrink-0 text-emerald-400" />
                    ) : (
                      <AlertCircle
                        className={`h-4 w-4 shrink-0 ${
                          item.required ? 'text-rose-400' : 'text-amber-400'
                        }`}
                      />
                    )}
                    <span className="text-sm font-medium text-zinc-100">{item.label}</span>
                  </div>
                  <TagBadge
                    tone={
                      item.installed
                        ? 'accent'
                        : item.required
                          ? 'danger'
                          : 'warn'
                    }
                  >
                    {item.installed
                      ? 'INSTALLED'
                      : item.required
                        ? 'ACTION REQUIRED'
                        : 'OPTIONAL · MISSING'}
                  </TagBadge>
                </div>
                <p className="mt-1 pl-6 font-mono text-[11px] text-zinc-400">{item.detail}</p>
                {item.remediation && (
                  <p className="mt-1.5 pl-6 text-xs text-amber-200/90">
                    Setup: <code className="rounded bg-black/40 px-1.5 py-0.5 font-mono text-[11px]">{item.remediation}</code>
                  </p>
                )}
              </div>
            ))}
          </div>
        </Panel>
      )}

      <div className="flex items-center justify-between">
        <p className="text-xs text-zinc-500">
          {requiredOk
            ? 'Core host requirements passed. You can launch NEXUS Studio now.'
            : 'Resolve required host items above before provisioning virtual machines.'}
        </p>
        <Button
          variant="primary"
          size="md"
          loading={completing}
          onClick={() => void onComplete()}
        >
          Continue to NEXUS Studio <ArrowRight className="h-3.5 w-3.5" />
        </Button>
      </div>
    </div>
  );
}
