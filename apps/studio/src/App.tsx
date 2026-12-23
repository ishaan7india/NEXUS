import { useCallback, useEffect, useState } from 'react';
import {
  Cpu,
  Grid,
  Layers,
  LayoutDashboard,
  PlusCircle,
  Settings,
  Smartphone,
  TabletSmartphone,
  Terminal,
} from 'lucide-react';
import { isTauriRuntime, nexusApi } from './lib/api';
import type {
  ActivityEntry,
  AlpineImageInfo,
  AndroidOverview,
  CreateNexusOsVmPayload,
  CreateVmPayload,
  DoctorReport,
  FirstRunReport,
  NexusOsDiscoveryReport,
  OsEntry,
  SettingsPatch,
  SettingsSnapshot,
  SnapshotEntry,
  StorageSummary,
  SystemReport,
  VmInspectReport,
  VmRecord,
} from './lib/types';
import { ErrorBanner } from './components/Ui';
import { DashboardPage } from './pages/DashboardPage';
import { DevicesPage } from './pages/DevicesPage';
import { CreateDevicePage } from './pages/CreateDevicePage';
import { OsLibraryPage } from './pages/OsLibraryPage';
import { DeviceDetailsPage } from './pages/DeviceDetailsPage';
import { ConsolePage } from './pages/ConsolePage';
import { SettingsPage } from './pages/SettingsPage';
import { AndroidPage } from './pages/AndroidPage';
import { KaiOsSimulatorPage } from './pages/KaiOsSimulatorPage';
import { IosSimulatorPage } from './pages/IosSimulatorPage';
import { SetupWizardPage } from './pages/SetupWizardPage';

type Page =
  | 'dashboard'
  | 'devices'
  | 'android'
  | 'create'
  | 'os'
  | 'kaios'
  | 'ios'
  | 'details'
  | 'console'
  | 'setup'
  | 'settings';

const NAV: Array<{ id: Page; label: string; icon: typeof LayoutDashboard }> = [
  { id: 'dashboard', label: 'Dashboard', icon: LayoutDashboard },
  { id: 'devices', label: 'My Devices', icon: Smartphone },
  { id: 'android', label: 'Android', icon: Cpu },
  { id: 'create', label: 'Create Device', icon: PlusCircle },
  { id: 'os', label: 'Operating Systems', icon: Layers },
  { id: 'kaios', label: 'KaiOS Sim', icon: Grid },
  { id: 'ios', label: 'iOS Sim', icon: TabletSmartphone },
  { id: 'console', label: 'Console', icon: Terminal },
  { id: 'settings', label: 'Settings', icon: Settings },
];

export default function App() {
  const [page, setPage] = useState<Page>('dashboard');
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [busyVmId, setBusyVmId] = useState<string | null>(null);

  const [system, setSystem] = useState<SystemReport | null>(null);
  const [doctor, setDoctor] = useState<DoctorReport | null>(null);
  const [vms, setVms] = useState<VmRecord[]>([]);
  const [osCatalog, setOsCatalog] = useState<OsEntry[]>([]);
  const [alpine, setAlpine] = useState<AlpineImageInfo | null>(null);
  const [nexusOs, setNexusOs] = useState<NexusOsDiscoveryReport | null>(null);
  const [initialNexusOsVersion, setInitialNexusOsVersion] = useState<string | null>(null);
  const [android, setAndroid] = useState<AndroidOverview | null>(null);
  const [activity, setActivity] = useState<ActivityEntry[]>([]);
  const [storage, setStorage] = useState<StorageSummary | null>(null);
  const [settings, setSettings] = useState<SettingsSnapshot | null>(null);
  const [firstRun, setFirstRun] = useState<FirstRunReport | null>(null);
  const [completingSetup, setCompletingSetup] = useState(false);

  const [selectedVmId, setSelectedVmId] = useState<string | null>(null);
  const [inspectReport, setInspectReport] = useState<VmInspectReport | null>(null);
  const [snapshots, setSnapshots] = useState<SnapshotEntry[]>([]);
  const [inspectLoading, setInspectLoading] = useState(false);
  const [logs, setLogs] = useState<string[]>([]);
  const [pollMs, setPollMs] = useState<number>(() => {
    const saved = Number(localStorage.getItem('nexus.pollMs'));
    return Number.isFinite(saved) && saved >= 0 ? saved : 3000;
  });

  const handlePollChange = (ms: number) => {
    setPollMs(ms);
    localStorage.setItem('nexus.pollMs', String(ms));
  };

  const showNotice = (msg: string) => {
    setNotice(msg);
    setTimeout(() => setNotice((curr) => (curr === msg ? null : curr)), 4500);
  };

  const refreshAll = useCallback(async () => {
    if (!isTauriRuntime()) {
      setLoading(false);
      setError(
        'NEXUS Studio is running outside the Tauri desktop runtime. Launch the compiled desktop app to access live NEXUS Core APIs.',
      );
      return;
    }
    setLoading(true);
    try {
      const [sys, doc, vmList, osList, alp, nxOs, andr, act, stor, cfg, fr] = await Promise.all([
        nexusApi.getSystemInfo(),
        nexusApi.runDoctor(),
        nexusApi.listVms(),
        nexusApi.getOsCatalog(),
        nexusApi.getAlpineImageInfo(),
        nexusApi.listNexusOsImages(false),
        nexusApi.getAndroidOverview(),
        nexusApi.getRecentActivity(25),
        nexusApi.getStorageSummary(),
        nexusApi.getSettingsSnapshot(),
        nexusApi.getFirstRunReport(),
      ]);
      setSystem(sys);
      setDoctor(doc);
      setVms(vmList);
      setOsCatalog(osList);
      setAlpine(alp);
      setNexusOs(nxOs);
      setAndroid(andr);
      setActivity(act);
      setStorage(stor);
      setSettings(cfg);
      setFirstRun(fr);
      if (!fr.completed) {
        setPage((curr) => (curr === 'dashboard' ? 'setup' : curr));
      }
      setSelectedVmId((curr) => curr ?? vmList[0]?.id ?? null);
      setError(null);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setLoading(false);
    }
  }, []);

  const refreshVmsAndLogs = useCallback(
    async (vmIdOverride?: string | null) => {
      if (!isTauriRuntime()) return;
      const targetId = vmIdOverride ?? selectedVmId;
      try {
        const vmList = await nexusApi.listVms();
        setVms(vmList);
        if (targetId) {
          const [logLines, insp] = await Promise.all([
            nexusApi.getVmLogs(targetId, 400),
            page === 'details' ? nexusApi.inspectVm(targetId) : Promise.resolve(null),
          ]);
          setLogs(logLines);
          if (insp) setInspectReport(insp);
        }
      } catch {
        // Keep last good state during background poll
      }
    },
    [selectedVmId, page],
  );

  useEffect(() => {
    void refreshAll();
  }, [refreshAll]);

  useEffect(() => {
    if (!pollMs || !isTauriRuntime()) return;
    const timer = setInterval(() => {
      void refreshVmsAndLogs();
    }, pollMs);
    return () => clearInterval(timer);
  }, [pollMs, refreshVmsAndLogs]);

  const openDetails = async (id: string) => {
    setSelectedVmId(id);
    setPage('details');
    setInspectLoading(true);
    try {
      const [insp, logLines, snapList] = await Promise.all([
        nexusApi.inspectVm(id),
        nexusApi.getVmLogs(id, 400),
        nexusApi.listVmSnapshots(id),
      ]);
      setInspectReport(insp);
      setLogs(logLines);
      setSnapshots(snapList);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setInspectLoading(false);
    }
  };

  const openConsole = async (id: string) => {
    setSelectedVmId(id);
    setPage('console');
    try {
      const logLines = await nexusApi.getVmLogs(id, 400);
      setLogs(logLines);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  };

  const handleStartVm = async (id: string) => {
    setError(null);
    setBusyVmId(id);
    try {
      const view = await nexusApi.startVm(id, false);
      showNotice(`Started ${view.name} (${view.state}${view.pid ? `, PID ${view.pid}` : ''}).`);
      await refreshVmsAndLogs(id);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusyVmId(null);
    }
  };

  const handleStopVm = async (id: string) => {
    setError(null);
    setBusyVmId(id);
    try {
      const res = await nexusApi.stopVm(id, false);
      showNotice(res.message);
      await refreshVmsAndLogs(id);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusyVmId(null);
    }
  };

  const handleDeleteVm = async (id: string, deleteDisk: boolean) => {
    setError(null);
    try {
      const removed = await nexusApi.deleteVm(id, true, deleteDisk);
      showNotice(
        `Deleted ${removed.name}${deleteDisk ? ' and its disk image' : ' (disk preserved)'}.`,
      );
      if (selectedVmId === id) {
        setSelectedVmId(null);
        setInspectReport(null);
      }
      await refreshAll();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
      throw e;
    }
  };

  const handleCreateVm = async (payload: CreateVmPayload) => {
    const created = await nexusApi.createVm(payload);
    showNotice(`Created VM ${created.name} (${created.id}).`);
    await refreshAll();
    await openDetails(created.id);
  };

  const handleCreateNexusOsVm = async (payload: CreateNexusOsVmPayload) => {
    const created = await nexusApi.createNexusOsVm(payload);
    showNotice(
      `Provisioned NEXUS OS VM ${created.name} (${created.id}) with dedicated writable ext4 disk.`,
    );
    setInitialNexusOsVersion(null);
    await refreshAll();
    await openDetails(created.id);
  };

  const handleVerifyNexusOs = async (version: string) => {
    const verified = await nexusApi.verifyNexusOsImage(version);
    setNexusOs((curr) =>
      curr
        ? {
            ...curr,
            images: curr.images.map((img) =>
              img.manifest.version === version ? verified : img,
            ),
          }
        : curr,
    );
    if (verified.verified) {
      showNotice(`NEXUS OS ${version} passed full SHA-256 verification.`);
    } else {
      throw new Error(
        `NEXUS OS ${version} failed SHA-256 verification: ${verified.verification_error ?? 'unknown error'}`,
      );
    }
  };

  const handleClearLogs = async () => {
    if (!selectedVmId) return;
    await nexusApi.clearVmLogs(selectedVmId, true);
    setLogs([]);
    showNotice('Serial console log cleared.');
  };

  const handlePauseVm = async (id: string) => {
    setError(null);
    setBusyVmId(id);
    try {
      await nexusApi.pauseVm(id);
      showNotice(`Paused ${id}.`);
      await openDetails(id);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusyVmId(null);
    }
  };

  const handleResumeVm = async (id: string) => {
    setError(null);
    setBusyVmId(id);
    try {
      await nexusApi.resumeVm(id);
      showNotice(`Resumed ${id}.`);
      await openDetails(id);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusyVmId(null);
    }
  };

  const handleRestartVm = async (id: string) => {
    setError(null);
    setBusyVmId(id);
    try {
      const view = await nexusApi.restartVm(id, false);
      showNotice(`Restarted ${view.name} (${view.state}).`);
      await openDetails(id);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusyVmId(null);
    }
  };

  const handleSetDisplay = async (id: string, backend: string) => {
    setError(null);
    try {
      await nexusApi.setVmDisplayBackend(id, backend);
      showNotice(`Display backend updated to '${backend}'.`);
      await openDetails(id);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  };

  const handleCreateSnapshot = async (id: string, name: string) => {
    setError(null);
    try {
      await nexusApi.createVmSnapshot(id, name);
      showNotice(`Created snapshot '${name}'.`);
      setSnapshots(await nexusApi.listVmSnapshots(id));
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
      throw e;
    }
  };

  const handleRestoreSnapshot = async (id: string, name: string) => {
    setError(null);
    try {
      await nexusApi.restoreVmSnapshot(id, name);
      showNotice(`Restored snapshot '${name}'.`);
      await openDetails(id);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  };

  const handleDeleteSnapshot = async (id: string, name: string) => {
    setError(null);
    try {
      await nexusApi.deleteVmSnapshot(id, name, true);
      showNotice(`Deleted snapshot '${name}'.`);
      setSnapshots(await nexusApi.listVmSnapshots(id));
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  };

  const handleExportBundle = async (id: string) => {
    setError(null);
    try {
      const dest = `N:\\NEXUS\\logs\\${id}-bundle.json`;
      await nexusApi.exportVmBundle(id, dest);
      showNotice(`Exported VM bundle to ${dest}.`);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  };

  const handleSaveSettings = async (patch: SettingsPatch) => {
    const saved = await nexusApi.saveSettings(patch);
    setSettings(saved);
    showNotice('Saved overrides to configurations/nexus.local.toml.');
  };

  const handleCompleteFirstRun = async () => {
    setCompletingSetup(true);
    try {
      await nexusApi.completeFirstRun();
      setFirstRun((curr) => (curr ? { ...curr, completed: true } : curr));
      setPage('dashboard');
      showNotice('Setup diagnostics saved. Welcome to NEXUS Studio v1.1.');
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setCompletingSetup(false);
    }
  };

  const activeVmCount = vms.filter((v) =>
    ['starting', 'running', 'booted', 'paused', 'stopping'].includes(v.state.toLowerCase()),
  ).length;

  return (
    <div className="flex h-screen w-screen overflow-hidden bg-obsidian text-zinc-100">
      <aside className="flex w-60 shrink-0 flex-col border-r border-hairline bg-[#0c1016] px-3 py-5">
        <div className="mb-7 flex items-center gap-3 px-2.5">
          <div className="flex h-8 w-8 items-center justify-center rounded-lg border border-accent/40 bg-accent/10 font-mono text-sm font-semibold text-accent shadow-[0_0_24px_rgba(110,231,210,0.08)]">
            N
          </div>
          <div>
            <p className="text-sm font-semibold tracking-[0.16em] text-zinc-50">NEXUS</p>
            <p className="font-mono text-[10px] uppercase tracking-[0.14em] text-zinc-500">
              Studio · v1.1.0
            </p>
          </div>
        </div>

        <nav className="flex-1 space-y-1" aria-label="Primary navigation">
          {NAV.map((item) => {
            const Icon = item.icon;
            const active =
              page === item.id || (page === 'details' && item.id === 'devices');
            return (
              <button
                key={item.id}
                type="button"
                onClick={() => setPage(item.id)}
                className={`flex w-full items-center gap-2.5 rounded-lg px-3 py-2 text-left text-[13px] transition-colors ${
                  active
                    ? 'bg-elevated font-medium text-zinc-50 ring-1 ring-white/10'
                    : 'text-zinc-400 hover:bg-white/[0.03] hover:text-zinc-200'
                }`}
              >
                <Icon
                  className={`h-4 w-4 shrink-0 ${active ? 'text-accent' : 'text-zinc-500'}`}
                />
                <span className="truncate">{item.label}</span>
                {item.id === 'devices' && activeVmCount > 0 && (
                  <span className="ml-auto rounded-full bg-accent/15 px-1.5 py-0.5 font-mono text-[10px] text-accent">
                    {activeVmCount}
                  </span>
                )}
              </button>
            );
          })}
        </nav>

        <div className="mt-4 rounded-lg border border-hairline bg-obsidian/80 p-3">
          <div className="flex items-center justify-between">
            <span className="font-mono text-[10px] uppercase tracking-wider text-zinc-500">
              Backend IPC
            </span>
            <span
              className={`h-1.5 w-1.5 rounded-full ${
                isTauriRuntime() ? 'bg-emerald-400' : 'bg-amber-400'
              }`}
            />
          </div>
          <p className="mt-1 text-[11px] leading-relaxed text-zinc-400">
            {system?.virtualization.qemu_installed
              ? `${system.virtualization.qemu_version ?? 'QEMU'} connected via nexus-core.`
              : isTauriRuntime()
                ? 'Tauri IPC connected.'
                : 'Browser preview (no IPC).'}
          </p>
        </div>
      </aside>

      <main className="flex flex-1 flex-col overflow-hidden">
        <div className="flex-1 overflow-y-auto px-8 py-7">
          <div className="mx-auto max-w-6xl space-y-5">
            {error && <ErrorBanner message={error} onDismiss={() => setError(null)} />}
            {notice && (
              <div className="rounded-lg border border-accent/25 bg-accent/10 px-4 py-2.5 text-xs text-accent">
                {notice}
              </div>
            )}

            {page === 'dashboard' && (
              <DashboardPage
                system={system}
                doctor={doctor}
                vms={vms}
                osCatalog={osCatalog}
                alpine={alpine}
                nexusOs={nexusOs}
                android={android}
                activity={activity}
                loading={loading}
                onRefresh={() => void refreshAll()}
                onInspectVm={(id) => void openDetails(id)}
                onOpenConsole={(id) => void openConsole(id)}
                onNavigate={(p) => {
                  if (p === 'create') setInitialNexusOsVersion(null);
                  setPage(p);
                }}
              />
            )}

            {page === 'devices' && (
              <DevicesPage
                vms={vms}
                busyId={busyVmId}
                loading={loading}
                onRefresh={() => void refreshAll()}
                onStart={(id) => void handleStartVm(id)}
                onStop={(id) => void handleStopVm(id)}
                onInspect={(id) => void openDetails(id)}
                onOpenConsole={(id) => void openConsole(id)}
                onDelete={handleDeleteVm}
                onCreateNew={() => setPage('create')}
              />
            )}

            {page === 'android' && (
              <AndroidPage
                overview={android}
                loading={loading}
                onRefresh={() => void refreshAll()}
                onNotice={showNotice}
              />
            )}

            {page === 'create' && (
              <CreateDevicePage
                alpine={alpine}
                nexusOs={nexusOs}
                android={android}
                system={system}
                initialNexusOsVersion={initialNexusOsVersion}
                onCreate={handleCreateVm}
                onCreateNexusOs={handleCreateNexusOsVm}
                onOpenAndroid={() => setPage('android')}
                onCancel={() => {
                  setInitialNexusOsVersion(null);
                  setPage('devices');
                }}
              />
            )}

            {page === 'os' && (
              <OsLibraryPage
                osCatalog={osCatalog}
                alpine={alpine}
                nexusOs={nexusOs}
                onVerifyNexusOs={handleVerifyNexusOs}
                onCreateNexusOsVm={(version) => {
                  setInitialNexusOsVersion(version);
                  setPage('create');
                }}
              />
            )}

            {page === 'kaios' && <KaiOsSimulatorPage />}

            {page === 'ios' && <IosSimulatorPage />}

            {page === 'details' && (
              <DeviceDetailsPage
                report={inspectReport}
                logs={logs}
                snapshots={snapshots}
                loading={inspectLoading}
                busy={busyVmId === selectedVmId}
                onBack={() => setPage('devices')}
                onRefresh={() => selectedVmId && void openDetails(selectedVmId)}
                onStart={(id) => void handleStartVm(id)}
                onStop={(id) => void handleStopVm(id)}
                onPause={(id) => void handlePauseVm(id)}
                onResume={(id) => void handleResumeVm(id)}
                onRestart={(id) => void handleRestartVm(id)}
                onSetDisplay={(id, b) => void handleSetDisplay(id, b)}
                onCreateSnapshot={handleCreateSnapshot}
                onRestoreSnapshot={handleRestoreSnapshot}
                onDeleteSnapshot={handleDeleteSnapshot}
                onExportBundle={handleExportBundle}
                onOpenConsole={(id) => void openConsole(id)}
              />
            )}

            {page === 'console' && (
              <ConsolePage
                vms={vms}
                selectedVmId={selectedVmId}
                logs={logs}
                autoFollow={pollMs > 0}
                onSelectVm={(id) => void openConsole(id)}
                onRefreshLogs={() => void refreshVmsAndLogs()}
                onClearLogs={handleClearLogs}
                onSendCommand={(id, cmd) => nexusApi.vmSerialSend(id, cmd, 3)}
              />
            )}

            {page === 'setup' && (
              <SetupWizardPage
                report={firstRun}
                loading={loading}
                completing={completingSetup}
                onRecheck={() => void refreshAll()}
                onComplete={handleCompleteFirstRun}
              />
            )}

            {page === 'settings' && (
              <SettingsPage
                settings={settings}
                storage={storage}
                pollMs={pollMs}
                onChangePollMs={handlePollChange}
                onSaveSettings={handleSaveSettings}
                onOpenSetupWizard={() => setPage('setup')}
              />
            )}
          </div>
        </div>
      </main>
    </div>
  );
}
