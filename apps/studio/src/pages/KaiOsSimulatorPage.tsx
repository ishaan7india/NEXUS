import { useEffect, useState } from 'react';
import { ArrowDown, ArrowLeft, ArrowRight, ArrowUp, CornerDownLeft, RotateCcw, Upload } from 'lucide-react';
import { Button, KeyValueRow, Panel, TagBadge } from '../components/Ui';

type KaiApp = 'home' | 'clock' | 'notes' | 'calc' | 'sysinfo' | 'manifest';

interface KaiManifest {
  name?: string;
  description?: string;
  version?: string;
  launch_path?: string;
  developer?: { name?: string };
  permissions?: Record<string, unknown>;
}

const APPS: Array<{ id: Exclude<KaiApp, 'home'>; label: string; color: string; short: string }> = [
  { id: 'clock', label: 'Clock', color: 'bg-cyan-400 text-slate-950', short: 'CLK' },
  { id: 'notes', label: 'Notes', color: 'bg-amber-400 text-slate-950', short: 'NTE' },
  { id: 'calc', label: 'Calc', color: 'bg-emerald-400 text-slate-950', short: 'CLC' },
  { id: 'sysinfo', label: 'Device', color: 'bg-blue-400 text-slate-950', short: 'SYS' },
  { id: 'manifest', label: 'WebApp', color: 'bg-violet-400 text-slate-950', short: 'APP' },
];

const SAMPLE_MANIFEST = JSON.stringify(
  {
    name: 'NEXUS Field Notes',
    description: 'Sample KaiOS packaged web app manifest',
    version: '1.0.0',
    launch_path: '/index.html',
    developer: { name: 'NEXUS Lab' },
    permissions: { storage: { description: 'Save local notes' } },
  },
  null,
  2,
);

export function KaiOsSimulatorPage() {
  const [profile, setProfile] = useState<'qvga' | 'vga'>('qvga');
  const [app, setApp] = useState<KaiApp>('home');
  const [selected, setSelected] = useState(0);
  const [now, setNow] = useState(() => new Date());
  const [note, setNote] = useState('Press D-pad or keyboard arrows to navigate.');
  const [calcExpr, setCalcExpr] = useState('12+30');
  const [calcRes, setCalcRes] = useState('42');
  const [manifestText, setManifestText] = useState(SAMPLE_MANIFEST);
  const [manifestErr, setManifestErr] = useState<string | null>(null);
  const [parsedManifest, setParsedManifest] = useState<KaiManifest | null>(() =>
    JSON.parse(SAMPLE_MANIFEST),
  );

  useEffect(() => {
    const id = setInterval(() => setNow(new Date()), 1000);
    return () => clearInterval(id);
  }, []);

  const move = (delta: number) => {
    if (app === 'home') {
      setSelected((s) => (s + delta + APPS.length) % APPS.length);
    }
  };

  const confirm = () => {
    if (app === 'home') {
      setApp(APPS[selected].id);
    } else if (app === 'calc') {
      evaluateCalc();
    }
  };

  const back = () => {
    if (app !== 'home') setApp('home');
  };

  const evaluateCalc = () => {
    // Safe arithmetic parser: digits, +, -, *, /, parentheses, spaces, decimal only.
    if (!/^[0-9+\-*/().\s]{1,40}$/.test(calcExpr)) {
      setCalcRes('ERR');
      return;
    }
    try {
      const fn = new Function(`"use strict"; return (${calcExpr});`);
      const val = Number(fn());
      setCalcRes(Number.isFinite(val) ? String(Number(val.toFixed(6))) : 'ERR');
    } catch {
      setCalcRes('ERR');
    }
  };

  const validateManifest = () => {
    try {
      const parsed = JSON.parse(manifestText) as KaiManifest;
      if (!parsed.name || !parsed.launch_path) {
        setManifestErr('manifest.webapp requires "name" and "launch_path" fields.');
        setParsedManifest(null);
        return;
      }
      setParsedManifest(parsed);
      setManifestErr(null);
    } catch (e) {
      setManifestErr(e instanceof Error ? e.message : String(e));
      setParsedManifest(null);
    }
  };

  const screenW = profile === 'qvga' ? 240 : 320;
  const screenH = profile === 'qvga' ? 320 : 426;

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <p className="font-mono text-[10px] uppercase tracking-[0.2em] text-amber-300">
            Milestone 6 · Feature-Phone Profile
          </p>
          <h2 className="mt-1 text-2xl font-semibold tracking-tight text-zinc-50">
            KaiOS Development Simulator
          </h2>
          <p className="mt-1 text-xs text-zinc-400">
            Interactive keypad, D-pad, viewport, and <code className="font-mono text-zinc-200">manifest.webapp</code> validator.
            Not a native Gecko/KaiOS system image.
          </p>
        </div>
        <TagBadge tone="warn">DEVELOPMENT SIMULATOR · NOT GENUINE KAIOS</TagBadge>
      </div>

      <div className="grid gap-6 lg:grid-cols-[auto_1fr]">
        <div className="flex flex-col items-center rounded-2xl border border-hairline bg-[#0b0e14] p-6 shadow-2xl">
          <div className="mb-3 flex items-center gap-2">
            <Button
              variant={profile === 'qvga' ? 'primary' : 'secondary'}
              size="xs"
              onClick={() => setProfile('qvga')}
            >
              240×320 QVGA
            </Button>
            <Button
              variant={profile === 'vga' ? 'primary' : 'secondary'}
              size="xs"
              onClick={() => setProfile('vga')}
            >
              320×426 Large
            </Button>
          </div>

          <div
            className="flex flex-col overflow-hidden rounded-[22px] border-4 border-zinc-800 bg-zinc-950 p-3 shadow-inner"
            style={{ width: screenW + 32 }}
          >
            {/* Speaker grille */}
            <div className="mx-auto mb-2 h-1.5 w-14 rounded-full bg-zinc-800" />

            {/* LCD viewport */}
            <div
              className="flex flex-col overflow-hidden rounded-md border border-white/10 bg-[#0d111a] text-zinc-100"
              style={{ width: screenW, height: screenH }}
            >
              <div className="flex items-center justify-between bg-black/50 px-2 py-1 font-mono text-[9px] text-zinc-400">
                <span>SIM · 4G</span>
                <span>{now.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}</span>
              </div>

              <div className="flex-1 overflow-y-auto p-3">
                {app === 'home' && (
                  <div className="grid grid-cols-3 gap-2">
                    {APPS.map((item, idx) => (
                      <button
                        key={item.id}
                        type="button"
                        onClick={() => {
                          setSelected(idx);
                          setApp(item.id);
                        }}
                        className={`flex flex-col items-center rounded-lg border p-2 text-center transition-colors ${
                          selected === idx
                            ? 'border-accent bg-accent/15'
                            : 'border-white/5 bg-white/[0.03]'
                        }`}
                      >
                        <span
                          className={`flex h-9 w-9 items-center justify-center rounded-lg font-mono text-[10px] font-bold ${item.color}`}
                        >
                          {item.short}
                        </span>
                        <span className="mt-1 text-[10px] text-zinc-200">{item.label}</span>
                      </button>
                    ))}
                  </div>
                )}

                {app === 'clock' && (
                  <div className="flex h-full flex-col items-center justify-center text-center">
                    <p className="font-mono text-3xl font-semibold text-accent">
                      {now.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', second: '2-digit' })}
                    </p>
                    <p className="mt-2 font-mono text-[10px] text-zinc-400">
                      {now.toDateString()}
                    </p>
                  </div>
                )}

                {app === 'notes' && (
                  <div className="space-y-2">
                    <p className="font-mono text-[10px] uppercase text-amber-300">Notes (Sim)</p>
                    <textarea
                      value={note}
                      onChange={(e) => setNote(e.target.value)}
                      rows={8}
                      className="w-full rounded border border-white/10 bg-black/40 p-2 font-mono text-[11px] text-zinc-100 focus:border-accent focus:outline-none"
                    />
                  </div>
                )}

                {app === 'calc' && (
                  <div className="space-y-2">
                    <p className="font-mono text-[10px] uppercase text-emerald-300">Calculator</p>
                    <input
                      value={calcExpr}
                      onChange={(e) => setCalcExpr(e.target.value)}
                      className="w-full rounded border border-white/10 bg-black/40 px-2 py-1 font-mono text-xs text-zinc-100"
                    />
                    <Button variant="primary" size="xs" onClick={evaluateCalc}>
                      Compute
                    </Button>
                    <div className="rounded border border-emerald-400/20 bg-emerald-400/10 p-2 font-mono text-lg text-emerald-200">
                      = {calcRes}
                    </div>
                  </div>
                )}

                {app === 'sysinfo' && (
                  <div className="space-y-1 font-mono text-[10px] text-zinc-300">
                    <p className="text-blue-300">KaiOS Profile (Simulated)</p>
                    <p>Viewport: {screenW}×{screenH}</p>
                    <p>Input: D-Pad + T9 Keypad</p>
                    <p>Runtime: React UI Simulator</p>
                    <p>Genuine Gecko OS: No</p>
                  </div>
                )}

                {app === 'manifest' && (
                  <div className="space-y-1 font-mono text-[10px] text-zinc-300">
                    <p className="text-violet-300">Loaded manifest.webapp</p>
                    {parsedManifest ? (
                      <>
                        <p>Name: {parsedManifest.name}</p>
                        <p>Ver: {parsedManifest.version ?? '—'}</p>
                        <p>Entry: {parsedManifest.launch_path}</p>
                        <p>Dev: {parsedManifest.developer?.name ?? '—'}</p>
                      </>
                    ) : (
                      <p className="text-rose-300">Invalid manifest JSON</p>
                    )}
                  </div>
                )}
              </div>

              {/* Softkey bar */}
              <div className="flex items-center justify-between border-t border-white/10 bg-black/60 px-2.5 py-1 font-mono text-[9px] text-zinc-300">
                <button type="button" onClick={() => setApp('home')}>Home</button>
                <button type="button" className="font-semibold text-accent" onClick={confirm}>
                  {app === 'home' ? 'OPEN' : 'OK'}
                </button>
                <button type="button" onClick={back}>Back</button>
              </div>
            </div>

            {/* Hardware keypad */}
            <div className="mt-4 flex flex-col items-center gap-2">
              <div className="flex w-full justify-between px-2">
                <Button variant="secondary" size="xs" onClick={() => setApp('home')}>L-Soft</Button>
                <Button variant="secondary" size="xs" onClick={back}>Back</Button>
              </div>
              <div className="grid grid-cols-3 gap-1">
                <div />
                <Button variant="secondary" size="xs" onClick={() => move(-3)} aria-label="Up">
                  <ArrowUp className="h-3.5 w-3.5" />
                </Button>
                <div />
                <Button variant="secondary" size="xs" onClick={() => move(-1)} aria-label="Left">
                  <ArrowLeft className="h-3.5 w-3.5" />
                </Button>
                <Button variant="primary" size="xs" onClick={confirm} aria-label="OK">
                  <CornerDownLeft className="h-3.5 w-3.5" />
                </Button>
                <Button variant="secondary" size="xs" onClick={() => move(1)} aria-label="Right">
                  <ArrowRight className="h-3.5 w-3.5" />
                </Button>
                <div />
                <Button variant="secondary" size="xs" onClick={() => move(3)} aria-label="Down">
                  <ArrowDown className="h-3.5 w-3.5" />
                </Button>
                <div />
              </div>
              <div className="mt-1 grid w-full grid-cols-3 gap-1 font-mono text-[10px]">
                {['1', '2 abc', '3 def', '4 ghi', '5 jkl', '6 mno', '7 pqrs', '8 tuv', '9 wxyz', '*', '0 +', '#'].map((k) => (
                  <button
                    key={k}
                    type="button"
                    onClick={() => {
                      if (app === 'calc' && /^[0-9*+]/.test(k)) {
                        setCalcExpr((e) => e + k[0]);
                      }
                    }}
                    className="rounded border border-white/10 bg-zinc-900 py-1 text-zinc-300 hover:bg-zinc-800"
                  >
                    {k}
                  </button>
                ))}
              </div>
            </div>
          </div>
        </div>

        <div className="space-y-4">
          <Panel eyebrow="Honest Technical Status" title="Runtime Classification">
            <KeyValueRow label="Execution Mode" value="Development Simulator (UI + Manifest Validator)" />
            <KeyValueRow label="Genuine KaiOS / Gecko" value="Not bundled on Windows (licensing/SDK availability)" />
            <KeyValueRow label="Supported Profiles" value="240×320 QVGA, 320×426 Large" mono />
            <KeyValueRow label="Keypad Input" value="D-pad, Softkeys, T9 Calculator buttons" />
          </Panel>

          <Panel
            eyebrow="App Manifest Tooling"
            title="KaiOS manifest.webapp Validator"
            action={
              <div className="flex items-center gap-2">
                <Button
                  variant="ghost"
                  size="xs"
                  onClick={() => {
                    setManifestText(SAMPLE_MANIFEST);
                    setManifestErr(null);
                  }}
                >
                  <RotateCcw className="h-3 w-3" /> Reset
                </Button>
                <Button
                  variant="primary"
                  size="xs"
                  onClick={() => {
                    validateManifest();
                    setApp('manifest');
                  }}
                >
                  <Upload className="h-3 w-3" /> Validate &amp; Preview
                </Button>
              </div>
            }
          >
            <textarea
              value={manifestText}
              onChange={(e) => setManifestText(e.target.value)}
              rows={11}
              className="w-full rounded-lg border border-white/10 bg-obsidian p-3 font-mono text-[11px] leading-5 text-zinc-200 focus:border-accent/50 focus:outline-none"
            />
            {manifestErr && (
              <p className="mt-2 font-mono text-xs text-rose-300">{manifestErr}</p>
            )}
          </Panel>
        </div>
      </div>
    </div>
  );
}
