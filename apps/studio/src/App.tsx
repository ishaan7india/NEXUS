import { useState } from 'react';
import {
  Activity,
  Box,
  Cpu,
  HardDrive,
  Layers,
  LayoutDashboard,
  Play,
  PlusCircle,
  Settings,
  Sliders,
  Smartphone,
  Terminal,
} from 'lucide-react';
import { STUDIO_ROUTES, type StudioRoute } from './lib/routes';

const ICONS: Record<StudioRoute, typeof LayoutDashboard> = {
  welcome: Box,
  dashboard: LayoutDashboard,
  devices: Smartphone,
  'create-device': PlusCircle,
  'device-config': Sliders,
  emulator: Play,
  'os-library': Layers,
  'nexus-os': Cpu,
  performance: Activity,
  storage: HardDrive,
  devtools: Terminal,
  settings: Settings,
};

const GROUPS: Array<'Workspace' | 'Platforms' | 'System'> = [
  'Workspace',
  'Platforms',
  'System',
];

export default function App() {
  const [active, setActive] = useState<StudioRoute>('welcome');
  const current = STUDIO_ROUTES.find((r) => r.id === active) ?? STUDIO_ROUTES[0];

  return (
    <div className="flex h-screen w-screen overflow-hidden bg-obsidian text-zinc-100">
      <aside className="flex w-60 shrink-0 flex-col border-r border-hairline bg-surface/90 px-3 py-5">
        <div className="mb-6 flex items-center gap-2.5 px-2.5">
          <div className="flex h-7 w-7 items-center justify-center rounded-md border border-accent/40 bg-accent/10 font-mono text-xs font-semibold text-accent">
            N
          </div>
          <div>
            <p className="text-sm font-semibold tracking-[0.14em] text-zinc-100">
              NEXUS
            </p>
            <p className="font-mono text-[10px] uppercase tracking-widest text-zinc-500">
              Studio · v0.1.0
            </p>
          </div>
        </div>

        <nav className="flex-1 space-y-5 overflow-y-auto pr-1" aria-label="Studio navigation">
          {GROUPS.map((group) => (
            <div key={group}>
              <p className="mb-1.5 px-2.5 font-mono text-[10px] font-medium uppercase tracking-[0.16em] text-zinc-500">
                {group}
              </p>
              <div className="space-y-0.5">
                {STUDIO_ROUTES.filter((r) => r.group === group).map((route) => {
                  const Icon = ICONS[route.id];
                  const isActive = route.id === active;
                  return (
                    <button
                      key={route.id}
                      type="button"
                      onClick={() => setActive(route.id)}
                      className={`flex w-full items-center justify-between rounded-md px-2.5 py-1.5 text-left text-[13px] transition-colors ${
                        isActive
                          ? 'bg-elevated text-zinc-100 ring-1 ring-white/10'
                          : 'text-zinc-400 hover:bg-white/[0.03] hover:text-zinc-200'
                      }`}
                    >
                      <span className="flex items-center gap-2.5 truncate">
                        <Icon className="h-3.5 w-3.5 shrink-0 text-zinc-500" />
                        <span className="truncate">{route.label}</span>
                      </span>
                      <span className="font-mono text-[9px] uppercase text-zinc-500">
                        {route.milestone}
                      </span>
                    </button>
                  );
                })}
              </div>
            </div>
          ))}
        </nav>

        <div className="mt-4 rounded-md border border-hairline bg-obsidian/70 p-2.5">
          <p className="font-mono text-[10px] uppercase tracking-wider text-zinc-500">
            Milestone 1 · Foundation
          </p>
          <p className="mt-1 text-xs leading-relaxed text-zinc-400">
            Tauri IPC bridge connects live <code className="text-zinc-200">nexus-core</code> telemetry in Milestone 3.
          </p>
        </div>
      </aside>

      <main className="flex flex-1 flex-col overflow-y-auto">
        <header className="flex items-center justify-between border-b border-hairline px-8 py-4">
          <div>
            <p className="font-mono text-[10px] uppercase tracking-[0.18em] text-zinc-500">
              {current.group} · {current.milestone}
            </p>
            <h1 className="mt-0.5 text-lg font-medium tracking-tight text-zinc-100">
              {current.label}
            </h1>
          </div>
          <span className="rounded-full border border-hairline bg-elevated px-2.5 py-1 font-mono text-[10px] uppercase tracking-wider text-zinc-300">
            {current.status}
          </span>
        </header>

        <section className="mx-auto w-full max-w-4xl flex-1 px-8 py-10">
          {active === 'welcome' ? <WelcomeView /> : <PlannedView description={current.description} milestone={current.milestone} label={current.label} />}
        </section>
      </main>
    </div>
  );
}

function WelcomeView() {
  const milestones = [
    { id: 'M1', title: 'Foundation & CLI', state: 'TESTED', detail: 'Rust workspace, SQLite device store, host/WHPX/storage detection, CLI, docs.' },
    { id: 'M2', title: 'First Virtual Device', state: 'PLANNED', detail: 'QEMU integration booting a genuine ARM64 Linux guest.' },
    { id: 'M3', title: 'NEXUS Studio IPC', state: 'PLANNED', detail: 'Connect this React/Tauri shell to live nexus-core metrics and device CRUD.' },
    { id: 'M4', title: 'Android Integration', state: 'PLANNED', detail: 'Official Android SDK, Emulator, AVD, ADB, and APK workflows.' },
    { id: 'M5', title: 'NEXUS OS', state: 'PLANNED', detail: 'Original ARM64 Linux-based mobile OS, services, UI, and app SDK.' },
    { id: 'M6', title: 'KaiOS & iOS Sim', state: 'PLANNED', detail: 'Clearly labeled KaiOS dev simulator and iOS UI simulator profiles.' },
  ];

  return (
    <div className="space-y-8">
      <div className="space-y-3">
        <p className="font-mono text-xs uppercase tracking-[0.2em] text-accent">
          Universal Mobile Emulation &amp; OS Platform
        </p>
        <h2 className="text-3xl font-semibold tracking-tight text-zinc-50">
          Infrastructure first. Operating systems second.
        </h2>
        <p className="max-w-2xl text-sm leading-relaxed text-zinc-400">
          This desktop shell intentionally does not display fabricated VM metrics or mock emulator frames.
          Use the <code className="font-mono text-zinc-200">nexus</code> CLI during Milestones 1–2 for live host diagnostics,
          storage verification, and SQLite-backed device management. Live Tauri IPC integration lands in Milestone 3.
        </p>
      </div>

      <div className="rounded-lg border border-hairline bg-surface p-5">
        <p className="font-mono text-[10px] uppercase tracking-[0.16em] text-zinc-500">
          Active Milestone 1 Commands
        </p>
        <pre className="mt-3 overflow-x-auto font-mono text-xs leading-6 text-zinc-200">
{`cargo run --bin nexus -- system info
cargo run --bin nexus -- doctor
cargo run --bin nexus -- os list
cargo run --bin nexus -- device create --name "Lab ARM64" --os nexus-os
cargo run --bin nexus -- device list`}
        </pre>
      </div>

      <div>
        <h3 className="mb-3 font-mono text-[10px] uppercase tracking-[0.16em] text-zinc-500">
          Engineering Roadmap
        </h3>
        <div className="grid gap-3 sm:grid-cols-2">
          {milestones.map((m) => (
            <div key={m.id} className="rounded-lg border border-hairline bg-surface/70 p-4">
              <div className="flex items-center justify-between">
                <span className="font-mono text-xs text-accent">{m.id}</span>
                <span className="font-mono text-[10px] uppercase tracking-wider text-zinc-500">
                  {m.state}
                </span>
              </div>
              <p className="mt-1.5 text-sm font-medium text-zinc-100">{m.title}</p>
              <p className="mt-1 text-xs leading-relaxed text-zinc-400">{m.detail}</p>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}

function PlannedView({
  label,
  milestone,
  description,
}: {
  label: string;
  milestone: string;
  description: string;
}) {
  return (
    <div className="rounded-lg border border-hairline bg-surface p-8">
      <p className="font-mono text-[10px] uppercase tracking-[0.18em] text-zinc-500">
        Scheduled for {milestone} · Not wired to backend yet
      </p>
      <h2 className="mt-2 text-xl font-medium text-zinc-100">{label}</h2>
      <p className="mt-2 max-w-xl text-sm leading-relaxed text-zinc-400">{description}</p>
      <p className="mt-5 text-xs text-zinc-500">
        Per NEXUS engineering policy, this screen displays no placeholder metrics or simulated controls until the corresponding <code className="text-zinc-300">nexus-core</code> IPC commands are implemented and tested.
      </p>
    </div>
  );
}
