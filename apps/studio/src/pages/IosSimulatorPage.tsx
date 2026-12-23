import { useState } from 'react';
import { ChevronLeft, Globe, RotateCw, Sun, Moon } from 'lucide-react';
import { Button, KeyValueRow, Panel, TagBadge } from '../components/Ui';

interface IosProfile {
  id: string;
  label: string;
  width: number;
  height: number;
  dpr: number;
  safeTop: number;
  safeBottom: number;
  island: boolean;
}

const PROFILES: IosProfile[] = [
  { id: 'se', label: 'iPhone SE (3rd Gen)', width: 375, height: 667, dpr: 2, safeTop: 20, safeBottom: 0, island: false },
  { id: '15', label: 'iPhone 15', width: 393, height: 852, dpr: 3, safeTop: 59, safeBottom: 34, island: true },
  { id: '15pm', label: 'iPhone 15 Pro Max', width: 430, height: 932, dpr: 3, safeTop: 59, safeBottom: 34, island: true },
  { id: 'ipad-mini', label: 'iPad mini', width: 744, height: 1133, dpr: 2, safeTop: 24, safeBottom: 20, island: false },
];

type ScreenId = 'home' | 'settings' | 'about' | 'preview';

export function IosSimulatorPage() {
  const [profileId, setProfileId] = useState('15');
  const [landscape, setLandscape] = useState(false);
  const [dark, setDark] = useState(true);
  const [stack, setStack] = useState<ScreenId[]>(['home']);
  const [previewUrl, setPreviewUrl] = useState('https://example.com');
  const [loadedUrl, setLoadedUrl] = useState<string | null>(null);

  const profile = PROFILES.find((p) => p.id === profileId) ?? PROFILES[1];
  const scale = landscape ? 0.56 : profile.id === 'ipad-mini' ? 0.44 : 0.62;
  const viewW = Math.round((landscape ? profile.height : profile.width) * scale);
  const viewH = Math.round((landscape ? profile.width : profile.height) * scale);
  const current = stack[stack.length - 1];

  const push = (id: ScreenId) => setStack((s) => [...s, id]);
  const pop = () => setStack((s) => (s.length > 1 ? s.slice(0, -1) : s));

  const bg = dark ? 'bg-[#0b0e14] text-zinc-100' : 'bg-[#f4f5f7] text-zinc-900';
  const card = dark ? 'bg-white/[0.06] border-white/10' : 'bg-white border-zinc-200';

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <p className="font-mono text-[10px] uppercase tracking-[0.2em] text-amber-300">
            Milestone 6 · Responsive UI &amp; Navigation Preview
          </p>
          <h2 className="mt-1 text-2xl font-semibold tracking-tight text-zinc-50">
            iOS UI Simulator
          </h2>
          <p className="mt-1 text-xs text-zinc-400">
            Windows interface, safe-area, navigation stack, and sandboxed web viewport preview.
            Subject to Apple hardware/licensing restrictions — <strong className="text-zinc-200">NOT genuine iOS execution</strong>.
          </p>
        </div>
        <TagBadge tone="warn">UI SIMULATOR ONLY · NOT GENUINE iOS</TagBadge>
      </div>

      <div className="grid gap-6 xl:grid-cols-[1fr_340px]">
        <Panel className="flex flex-col items-center justify-center bg-[#07090e] py-8">
          <div className="mb-5 flex flex-wrap items-center justify-center gap-2">
            <select
              value={profileId}
              onChange={(e) => setProfileId(e.target.value)}
              className="rounded-md border border-white/10 bg-surface px-3 py-1.5 font-mono text-xs text-zinc-100"
            >
              {PROFILES.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.label} ({p.width}×{p.height})
                </option>
              ))}
            </select>
            <Button variant="secondary" size="xs" onClick={() => setLandscape((l) => !l)}>
              <RotateCw className="h-3.5 w-3.5" /> {landscape ? 'Portrait' : 'Landscape'}
            </Button>
            <Button variant="secondary" size="xs" onClick={() => setDark((d) => !d)}>
              {dark ? <Sun className="h-3.5 w-3.5" /> : <Moon className="h-3.5 w-3.5" />}
              {dark ? 'Light' : 'Dark'}
            </Button>
          </div>

          <div
            className={`relative flex flex-col overflow-hidden rounded-[34px] border-[6px] border-zinc-800 shadow-[0_24px_80px_rgba(0,0,0,0.75)] ${bg}`}
            style={{ width: viewW, height: viewH }}
          >
            {/* Status bar & Dynamic Island */}
            <div className="relative flex h-9 shrink-0 items-center justify-between px-4 font-mono text-[10px] opacity-80">
              <span>9:41</span>
              {profile.island && !landscape && (
                <span className="h-4 w-20 rounded-full bg-black" />
              )}
              <span>SIM</span>
            </div>

            {/* Navigation bar */}
            {current !== 'home' && (
              <div className={`flex shrink-0 items-center border-b px-3 py-2 text-xs ${card}`}>
                <button type="button" onClick={pop} className="flex items-center text-accent">
                  <ChevronLeft className="h-4 w-4" /> Back
                </button>
                <span className="ml-2 font-semibold capitalize">{current}</span>
              </div>
            )}

            {/* Screen body */}
            <div className="flex-1 overflow-y-auto p-4 text-xs">
              {current === 'home' && (
                <div className="space-y-4">
                  <div className={`rounded-xl border p-3 ${card}`}>
                    <p className="font-mono text-[9px] uppercase tracking-wider text-amber-400">
                      Non-Native UI Preview
                    </p>
                    <p className="mt-1 font-medium">{profile.label}</p>
                    <p className="mt-0.5 text-[10px] opacity-70">
                      {profile.width}×{profile.height} CSS px @ {profile.dpr}x
                    </p>
                  </div>

                  <div className="grid grid-cols-3 gap-2.5 text-center">
                    {[
                      { id: 'settings' as const, label: 'Settings', color: 'bg-zinc-600' },
                      { id: 'preview' as const, label: 'Web View', color: 'bg-sky-500' },
                      { id: 'about' as const, label: 'About', color: 'bg-emerald-500' },
                    ].map((tile) => (
                      <button
                        key={tile.id}
                        type="button"
                        onClick={() => push(tile.id)}
                        className="flex flex-col items-center gap-1"
                      >
                        <span className={`h-11 w-11 rounded-2xl ${tile.color} shadow`} />
                        <span className="text-[10px]">{tile.label}</span>
                      </button>
                    ))}
                  </div>
                </div>
              )}

              {current === 'settings' && (
                <div className="space-y-2">
                  <div className={`flex items-center justify-between rounded-lg border p-3 ${card}`}>
                    <span>Appearance</span>
                    <button type="button" onClick={() => setDark((d) => !d)} className="text-accent">
                      {dark ? 'Dark' : 'Light'}
                    </button>
                  </div>
                  <div className={`flex items-center justify-between rounded-lg border p-3 ${card}`}>
                    <span>Orientation</span>
                    <button type="button" onClick={() => setLandscape((l) => !l)} className="text-accent">
                      {landscape ? 'Landscape' : 'Portrait'}
                    </button>
                  </div>
                  <button
                    type="button"
                    onClick={() => push('about')}
                    className={`flex w-full items-center justify-between rounded-lg border p-3 ${card}`}
                  >
                    <span>Legal &amp; Licensing</span>
                    <span className="opacity-60">›</span>
                  </button>
                </div>
              )}

              {current === 'about' && (
                <div className={`space-y-2 rounded-xl border p-3 ${card}`}>
                  <p className="font-semibold">Honest Boundary Notice</p>
                  <p className="text-[11px] leading-relaxed opacity-80">
                    Genuine iOS execution requires Apple-supported hardware and Xcode tooling on macOS. This view provides responsive UI geometry, safe-area guides, navigation-stack prototyping, and web-app previewing on Windows.
                  </p>
                </div>
              )}

              {current === 'preview' && (
                <div className="flex h-full flex-col gap-2">
                  {loadedUrl ? (
                    <iframe
                      title="iOS UI Web Preview"
                      src={loadedUrl}
                      sandbox="allow-scripts allow-forms"
                      className="h-full w-full rounded-lg border border-white/10 bg-white"
                    />
                  ) : (
                    <div className={`flex h-full flex-col items-center justify-center rounded-xl border p-4 text-center ${card}`}>
                      <Globe className="h-7 w-7 opacity-60" />
                      <p className="mt-2 text-[11px] opacity-75">
                        Load an HTTP/HTTPS URL from the inspector panel on the right to preview responsive layout inside this viewport.
                      </p>
                    </div>
                  )}
                </div>
              )}
            </div>

            {/* Home indicator */}
            {profile.safeBottom > 0 && (
              <div className="flex h-5 shrink-0 items-center justify-center">
                <span className={`h-1 w-24 rounded-full ${dark ? 'bg-white/40' : 'bg-black/30'}`} />
              </div>
            )}
          </div>
        </Panel>

        <div className="space-y-4">
          <Panel eyebrow="Viewport Metrics" title="Device Profile Inspector">
            <KeyValueRow label="Profile" value={profile.label} />
            <KeyValueRow
              label="CSS Viewport"
              value={landscape ? `${profile.height}×${profile.width}` : `${profile.width}×${profile.height}`}
              mono
            />
            <KeyValueRow label="Pixel Ratio (DPR)" value={`${profile.dpr}x`} mono />
            <KeyValueRow label="Safe Area Top / Bottom" value={`${profile.safeTop}px / ${profile.safeBottom}px`} mono />
            <KeyValueRow label="Nav Stack" value={stack.join(' → ')} mono />
            <KeyValueRow label="Genuine iOS Kernel" value="No (UI Simulator Only)" />
          </Panel>

          <Panel eyebrow="Developer Preview" title="Sandboxed Web Preview">
            <label className="block text-xs text-zinc-400">
              Preview URL (http:// or https://)
              <input
                value={previewUrl}
                onChange={(e) => setPreviewUrl(e.target.value)}
                className="mt-1.5 w-full rounded-md border border-white/10 bg-obsidian px-3 py-1.5 font-mono text-xs text-zinc-100"
              />
            </label>
            <div className="mt-3 flex gap-2">
              <Button
                variant="primary"
                size="xs"
                onClick={() => {
                  if (/^https?:\/\//i.test(previewUrl.trim())) {
                    setLoadedUrl(previewUrl.trim());
                    setStack(['home', 'preview']);
                  }
                }}
              >
                Load Preview
              </Button>
              <Button
                variant="ghost"
                size="xs"
                onClick={() => {
                  setLoadedUrl(null);
                  setStack(['home']);
                }}
              >
                Clear
              </Button>
            </div>
            <p className="mt-2 text-[11px] text-zinc-500">
              Some external sites block framing via <code className="font-mono">X-Frame-Options</code> / CSP. Local dev servers (e.g. <code className="font-mono">http://localhost:5173</code>) render directly.
            </p>
          </Panel>
        </div>
      </div>
    </div>
  );
}
