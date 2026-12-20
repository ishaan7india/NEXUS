import { useState } from 'react';
import {
  Package,
  Play,
  Plus,
  RefreshCw,
  Square,
  Terminal,
  Trash2,
  Upload,
} from 'lucide-react';
import type {
  AndroidDeviceInfo,
  AndroidOverview,
  CreateAvdPayload,
} from '../lib/types';
import { nexusApi } from '../lib/api';
import {
  Button,
  ConfirmModal,
  ErrorBanner,
  KeyValueRow,
  LoadingState,
  Panel,
  StateBadge,
  TagBadge,
} from '../components/Ui';

export function AndroidPage({
  overview,
  loading,
  onRefresh,
  onNotice,
}: {
  overview: AndroidOverview | null;
  loading: boolean;
  onRefresh: () => void;
  onNotice: (msg: string) => void;
}) {
  const [tab, setTab] = useState<'overview' | 'avds' | 'console' | 'apps'>('overview');
  const [err, setErr] = useState<string | null>(null);
  const [busy, setBusy] = useState<string | null>(null);

  // Create AVD form state
  const [showCreate, setShowCreate] = useState(false);
  const [avdName, setAvdName] = useState('NEXUS_Android_35');
  const [selectedImage, setSelectedImage] = useState('');
  const [ramMb, setRamMb] = useState(2048);
  const [diskGb, setDiskGb] = useState(6);

  // Delete confirm
  const [deleteName, setDeleteName] = useState<string | null>(null);

  // ADB / Logcat / Apps state
  const [selectedSerial, setSelectedSerial] = useState<string>('');
  const [deviceInfo, setDeviceInfo] = useState<AndroidDeviceInfo | null>(null);
  const [logcat, setLogcat] = useState<string[]>([]);
  const [logFilter, setLogFilter] = useState('');
  const [packages, setPackages] = useState<string[]>([]);
  const [apkPath, setApkPath] = useState('');

  if (loading && !overview) {
    return <LoadingState label="Probing Android SDK, Emulator, ADB, and AVDs…" />;
  }

  const sdk = overview?.sdk;
  const adbDevices = overview?.adb_devices ?? [];
  const activeSerial = selectedSerial || adbDevices[0]?.serial || '';

  const runAction = async (key: string, fn: () => Promise<void>) => {
    setErr(null);
    setBusy(key);
    try {
      await fn();
    } catch (e) {
      setErr(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(null);
    }
  };

  const handleCreateAvd = async () => {
    const pkg = selectedImage || sdk?.installed_system_images[0]?.package_id || '';
    if (!pkg) {
      setErr('No installed Android system image available.');
      return;
    }
    const payload: CreateAvdPayload = {
      name: avdName.trim(),
      system_image_package: pkg,
      device_profile: 'pixel_6',
      ram_mb: ramMb,
      disk_gb: diskGb,
      screen_width: 1080,
      screen_height: 2400,
      screen_density: 420,
    };
    await runAction('create-avd', async () => {
      await nexusApi.createAndroidAvd(payload);
      onNotice(`Created Android AVD "${payload.name}".`);
      setShowCreate(false);
      onRefresh();
    });
  };

  const loadLogcat = async () => {
    if (!activeSerial) return;
    await runAction('logcat', async () => {
      const [lines, info] = await Promise.all([
        nexusApi.getAndroidLogcat(activeSerial, 200, logFilter || undefined),
        nexusApi.getAndroidDeviceInfo(activeSerial),
      ]);
      setLogcat(lines);
      setDeviceInfo(info);
    });
  };

  const loadPackages = async () => {
    if (!activeSerial) return;
    await runAction('apps', async () => {
      const list = await nexusApi.listAndroidPackages(activeSerial, true);
      setPackages(list);
    });
  };

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <p className="font-mono text-[10px] uppercase tracking-[0.2em] text-zinc-500">
            Official Android Emulator &amp; ADB · Milestone 4
          </p>
          <h2 className="mt-1 text-2xl font-semibold tracking-tight text-zinc-50">
            Android
          </h2>
          <p className="mt-1 text-xs text-zinc-400">
            Manage x86_64 Android Virtual Devices (WHPX-accelerated on Windows 11), ADB diagnostics, logcat, and APKs.
          </p>
        </div>
        <div className="flex items-center gap-2">
          <TagBadge tone={sdk?.ready_for_emulator ? 'accent' : 'warn'}>
            {sdk?.ready_for_emulator ? 'SDK READY' : 'SETUP REQUIRED'}
          </TagBadge>
          <Button variant="secondary" onClick={onRefresh} loading={loading}>
            <RefreshCw className="h-3.5 w-3.5" /> Refresh
          </Button>
        </div>
      </div>

      {err && <ErrorBanner message={err} onDismiss={() => setErr(null)} />}

      <div className="flex flex-wrap gap-1.5 border-b border-hairline pb-3">
        {[
          { id: 'overview' as const, label: 'SDK & Diagnostics' },
          { id: 'avds' as const, label: `AVDs (${overview?.avds.length ?? 0})` },
          { id: 'console' as const, label: 'ADB & Logcat' },
          { id: 'apps' as const, label: 'Applications' },
        ].map((t) => (
          <Button
            key={t.id}
            variant={tab === t.id ? 'primary' : 'ghost'}
            size="sm"
            onClick={() => setTab(t.id)}
          >
            {t.label}
          </Button>
        ))}
      </div>

      {!sdk?.installed && (
        <Panel
          eyebrow="Setup Required"
          title="Official Android SDK Not Detected"
          action={<TagBadge tone="warn">No Mock Devices</TagBadge>}
        >
          <p className="text-xs leading-relaxed text-zinc-400">
            NEXUS does not fabricate Android emulators or substitute simulators when Google&apos;s official SDK is absent.
            Install OpenJDK 17 and the official Android SDK command-line tools, emulator, platform-tools, and one <code className="font-mono text-zinc-200">x86_64</code> system image:
          </p>
          <pre className="mt-3 overflow-x-auto rounded-lg border border-hairline bg-[#06080b] p-3 font-mono text-[11px] leading-5 text-zinc-200">
{`# Review licenses first: https://developer.android.com/studio/terms
powershell -ExecutionPolicy Bypass -File .\\scripts\\setup-android-sdk.ps1 -AcceptLicenses
nexus android doctor`}
          </pre>
        </Panel>
      )}

      {tab === 'overview' && overview && (
        <div className="grid gap-6 lg:grid-cols-2">
          <Panel eyebrow="Toolchain" title="Android SDK Components">
            <KeyValueRow label="SDK Directory" value={sdk?.sdk_dir ?? 'Not detected'} mono />
            <KeyValueRow label="Java (JDK)" value={sdk?.java_path ? `${sdk.java_path} (${sdk.java_version ?? '?'})` : 'Missing'} mono />
            <KeyValueRow label="Emulator" value={sdk?.emulator_version ?? (sdk?.emulator_path ? 'Found' : 'Missing')} mono />
            <KeyValueRow label="ADB" value={sdk?.adb_version ?? (sdk?.adb_path ? 'Found' : 'Missing')} mono />
            <KeyValueRow label="Platforms" value={sdk?.installed_platforms.join(', ') || 'None'} mono />
            <KeyValueRow label="System Images" value={`${sdk?.installed_system_images.length ?? 0} installed`} mono />
          </Panel>

          <Panel eyebrow="Readiness" title="Android Doctor Checks">
            <div className="space-y-2.5 text-xs">
              {overview.doctor.checks.map((c) => (
                <div key={c.id} className="rounded-lg border border-hairline bg-obsidian/50 p-3">
                  <div className="flex items-center justify-between gap-2">
                    <span className="font-medium text-zinc-200">{c.summary}</span>
                    <TagBadge
                      tone={
                        c.status === 'pass'
                          ? 'accent'
                          : c.status === 'fail'
                            ? 'danger'
                            : 'warn'
                      }
                    >
                      {c.status}
                    </TagBadge>
                  </div>
                  <p className="mt-1 text-[11px] text-zinc-500">{c.detail}</p>
                  {c.remediation && (
                    <p className="mt-1 text-[11px] text-amber-300/90">Hint: {c.remediation}</p>
                  )}
                </div>
              ))}
            </div>
          </Panel>
        </div>
      )}

      {tab === 'avds' && (
        <div className="space-y-4">
          <div className="flex items-center justify-between">
            <p className="text-xs text-zinc-400">
              One active guest (QEMU or Android Emulator) is allowed at a time by default on this 16 GB host.
            </p>
            <Button
              variant="primary"
              disabled={!sdk?.ready_for_emulator}
              onClick={() => setShowCreate((v) => !v)}
            >
              <Plus className="h-3.5 w-3.5" /> Create AVD
            </Button>
          </div>

          {showCreate && sdk?.ready_for_emulator && (
            <Panel title="Create Android Virtual Device (x86_64)">
              <div className="grid gap-4 sm:grid-cols-2">
                <label className="block text-xs text-zinc-300">
                  AVD Name
                  <input
                    value={avdName}
                    onChange={(e) => setAvdName(e.target.value)}
                    className="mt-1 w-full rounded-md border border-white/10 bg-obsidian px-3 py-1.5 font-mono text-xs text-zinc-100"
                  />
                </label>
                <label className="block text-xs text-zinc-300">
                  Installed System Image
                  <select
                    value={selectedImage || sdk.installed_system_images[0]?.package_id || ''}
                    onChange={(e) => setSelectedImage(e.target.value)}
                    className="mt-1 w-full rounded-md border border-white/10 bg-obsidian px-3 py-1.5 font-mono text-xs text-zinc-100"
                  >
                    {sdk.installed_system_images.map((img) => (
                      <option key={img.package_id} value={img.package_id}>
                        {img.package_id}
                      </option>
                    ))}
                  </select>
                </label>
                <label className="block text-xs text-zinc-300">
                  RAM Allocation ({ramMb} MB)
                  <input
                    type="range"
                    min={1024}
                    max={4096}
                    step={512}
                    value={ramMb}
                    onChange={(e) => setRamMb(Number(e.target.value))}
                    className="mt-2 w-full accent-[#6ee7d2]"
                  />
                </label>
                <label className="block text-xs text-zinc-300">
                  Data Partition ({diskGb} GB)
                  <input
                    type="range"
                    min={2}
                    max={16}
                    step={2}
                    value={diskGb}
                    onChange={(e) => setDiskGb(Number(e.target.value))}
                    className="mt-2 w-full accent-[#6ee7d2]"
                  />
                </label>
              </div>
              <div className="mt-4 flex justify-end gap-2">
                <Button variant="secondary" onClick={() => setShowCreate(false)}>
                  Cancel
                </Button>
                <Button variant="primary" loading={busy === 'create-avd'} onClick={() => void handleCreateAvd()}>
                  Create AVD
                </Button>
              </div>
            </Panel>
          )}

          {(overview?.avds.length ?? 0) === 0 ? (
            <Panel>
              <p className="py-6 text-center text-xs text-zinc-500">
                No Android Virtual Devices configured yet.
              </p>
            </Panel>
          ) : (
            <div className="grid gap-4 md:grid-cols-2">
              {overview?.avds.map((avd) => {
                const active = ['starting', 'running', 'booted'].includes(avd.runtime.state);
                return (
                  <Panel
                    key={avd.info.name}
                    eyebrow={`Android Emulator · API ${avd.info.api_level ?? '?'}`}
                    title={avd.info.name}
                    action={<StateBadge state={avd.runtime.state} />}
                  >
                    <KeyValueRow label="ABI" value={avd.info.abi ?? '—'} mono />
                    <KeyValueRow label="RAM / Storage" value={`${avd.info.ram_mb ?? '?'} MB / ${avd.info.disk_size ?? '?'}`} mono />
                    <KeyValueRow label="Display" value={avd.info.screen_width ? `${avd.info.screen_width}x${avd.info.screen_height} @ ${avd.info.screen_density}dpi` : '—'} mono />
                    <KeyValueRow label="ADB Serial" value={avd.runtime.serial ?? '—'} mono />
                    {avd.host_process_metrics && (
                      <KeyValueRow
                        label="Host Process Tree"
                        value={`CPU ${avd.host_process_metrics.cpu_percent.toFixed(1)}% · ${avd.host_process_metrics.memory_used_mb} MB (${avd.host_process_metrics.process_count} proc)`}
                        mono
                      />
                    )}
                    {avd.memory_warning && (
                      <p className="mt-2 text-[11px] text-amber-300">{avd.memory_warning}</p>
                    )}
                    <div className="mt-4 flex items-center justify-between border-t border-hairline pt-3">
                      <div className="flex gap-2">
                        {!active ? (
                          <Button
                            variant="primary"
                            loading={busy === `start-${avd.info.name}`}
                            onClick={() =>
                              void runAction(`start-${avd.info.name}`, async () => {
                                await nexusApi.startAndroidAvd(avd.info.name);
                                onNotice(`Started Android AVD "${avd.info.name}".`);
                                onRefresh();
                              })
                            }
                          >
                            <Play className="h-3.5 w-3.5" /> Start
                          </Button>
                        ) : (
                          <Button
                            variant="danger"
                            loading={busy === `stop-${avd.info.name}`}
                            onClick={() =>
                              void runAction(`stop-${avd.info.name}`, async () => {
                                await nexusApi.stopAndroidAvd(avd.info.name);
                                onNotice(`Stopped Android AVD "${avd.info.name}".`);
                                onRefresh();
                              })
                            }
                          >
                            <Square className="h-3.5 w-3.5" /> Stop
                          </Button>
                        )}
                      </div>
                      <Button
                        variant="ghost"
                        size="xs"
                        disabled={active}
                        onClick={() => setDeleteName(avd.info.name)}
                      >
                        <Trash2 className="h-3.5 w-3.5 text-rose-400" />
                      </Button>
                    </div>
                  </Panel>
                );
              })}
            </div>
          )}
        </div>
      )}

      {tab === 'console' && (
        <div className="space-y-4">
          <div className="flex flex-wrap items-center gap-2">
            <select
              value={activeSerial}
              onChange={(e) => setSelectedSerial(e.target.value)}
              className="rounded-md border border-white/10 bg-surface px-3 py-1.5 font-mono text-xs text-zinc-100"
            >
              {adbDevices.length === 0 && <option value="">No ADB devices online</option>}
              {adbDevices.map((d) => (
                <option key={d.serial} value={d.serial}>
                  {d.serial} ({d.state})
                </option>
              ))}
            </select>
            <input
              value={logFilter}
              onChange={(e) => setLogFilter(e.target.value)}
              placeholder="Filter logcat…"
              className="rounded-md border border-white/10 bg-obsidian px-3 py-1.5 text-xs text-zinc-100"
            />
            <Button variant="primary" disabled={!activeSerial} loading={busy === 'logcat'} onClick={() => void loadLogcat()}>
              <Terminal className="h-3.5 w-3.5" /> Fetch Logcat
            </Button>
            <Button
              variant="danger"
              disabled={!activeSerial}
              onClick={() =>
                void runAction('clear-logcat', async () => {
                  await nexusApi.clearAndroidLogcat(activeSerial);
                  setLogcat([]);
                  onNotice('Cleared Android logcat.');
                })
              }
            >
              Clear
            </Button>
          </div>

          {deviceInfo && (
            <Panel title={`Device Info · ${deviceInfo.serial}`}>
              <div className="grid gap-x-8 sm:grid-cols-2">
                <KeyValueRow label="Model" value={`${deviceInfo.manufacturer ?? '-'} ${deviceInfo.model ?? '-'}`} />
                <KeyValueRow label="Android / API" value={`${deviceInfo.android_version ?? '-'} (API ${deviceInfo.api_level ?? '-'})`} mono />
                <KeyValueRow label="ABI" value={deviceInfo.abi ?? '—'} mono />
                <KeyValueRow label="Boot Completed" value={deviceInfo.boot_completed ? 'Yes' : 'No'} />
                <KeyValueRow label="Screen" value={`${deviceInfo.screen_size ?? '-'} · ${deviceInfo.screen_density ?? '-'}`} mono />
                <KeyValueRow label="Battery" value={deviceInfo.battery.level !== null ? `${deviceInfo.battery.level}% (${deviceInfo.battery.powered ?? '-'})` : '—'} />
              </div>
            </Panel>
          )}

          <Panel title="Logcat Output">
            <pre className="max-h-96 overflow-auto rounded-lg border border-hairline bg-[#05070a] p-4 font-mono text-[11px] leading-5 text-zinc-200">
              {logcat.length > 0 ? logcat.join('\n') : '(no logcat output loaded — start an Android emulator and click Fetch Logcat)'}
            </pre>
          </Panel>
        </div>
      )}

      {tab === 'apps' && (
        <div className="space-y-4">
          <div className="flex flex-wrap items-center gap-2">
            <select
              value={activeSerial}
              onChange={(e) => setSelectedSerial(e.target.value)}
              className="rounded-md border border-white/10 bg-surface px-3 py-1.5 font-mono text-xs text-zinc-100"
            >
              {adbDevices.length === 0 && <option value="">No ADB devices online</option>}
              {adbDevices.map((d) => (
                <option key={d.serial} value={d.serial}>
                  {d.serial} ({d.state})
                </option>
              ))}
            </select>
            <Button variant="secondary" disabled={!activeSerial} loading={busy === 'apps'} onClick={() => void loadPackages()}>
              <Package className="h-3.5 w-3.5" /> Load Installed Apps
            </Button>
          </div>

          <Panel title="Install APK">
            <div className="flex flex-wrap gap-2">
              <input
                value={apkPath}
                onChange={(e) => setApkPath(e.target.value)}
                placeholder="Full path to local .apk file…"
                className="min-w-[260px] flex-1 rounded-md border border-white/10 bg-obsidian px-3 py-1.5 font-mono text-xs text-zinc-100"
              />
              <Button
                variant="primary"
                disabled={!activeSerial || !apkPath.trim()}
                loading={busy === 'install-apk'}
                onClick={() =>
                  void runAction('install-apk', async () => {
                    const out = await nexusApi.installAndroidApk(activeSerial, apkPath.trim());
                    onNotice(out.trim() || 'APK installed.');
                    await loadPackages();
                  })
                }
              >
                <Upload className="h-3.5 w-3.5" /> Install APK
              </Button>
            </div>
          </Panel>

          <Panel title="Third-Party Installed Packages (via ADB)">
            {packages.length === 0 ? (
              <p className="text-xs text-zinc-500">
                No third-party packages loaded. Start an Android emulator and click Load Installed Apps.
              </p>
            ) : (
              <div className="divide-y divide-hairline">
                {packages.map((pkg) => (
                  <div key={pkg} className="flex flex-wrap items-center justify-between gap-2 py-2.5 text-xs">
                    <span className="font-mono text-zinc-200">{pkg}</span>
                    <div className="flex gap-1.5">
                      <Button
                        variant="secondary"
                        size="xs"
                        onClick={() =>
                          void runAction(`launch-${pkg}`, async () => {
                            await nexusApi.launchAndroidApp(activeSerial, pkg);
                            onNotice(`Launched ${pkg}.`);
                          })
                        }
                      >
                        Launch
                      </Button>
                      <Button
                        variant="danger"
                        size="xs"
                        onClick={() =>
                          void runAction(`uninstall-${pkg}`, async () => {
                            await nexusApi.uninstallAndroidPackage(activeSerial, pkg);
                            onNotice(`Uninstalled ${pkg}.`);
                            await loadPackages();
                          })
                        }
                      >
                        Uninstall
                      </Button>
                    </div>
                  </div>
                ))}
              </div>
            )}
          </Panel>
        </div>
      )}

      {deleteName && (
        <ConfirmModal
          title={`Delete AVD "${deleteName}"?`}
          description="This permanently removes the Android Virtual Device through avdmanager."
          confirmLabel="Delete AVD"
          danger
          busy={busy === 'delete-avd'}
          onCancel={() => setDeleteName(null)}
          onConfirm={() =>
            void runAction('delete-avd', async () => {
              await nexusApi.deleteAndroidAvd(deleteName, true);
              onNotice(`Deleted AVD "${deleteName}".`);
              setDeleteName(null);
              onRefresh();
            })
          }
        />
      )}
    </div>
  );
}
