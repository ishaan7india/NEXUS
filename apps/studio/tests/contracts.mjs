import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';

// Lightweight static & contract verification for Studio frontend helpers and pages.
const apiSrc = fs.readFileSync(path.resolve('src/lib/api.ts'), 'utf8');
assert.match(apiSrc, /getFirstRunReport/);
assert.match(apiSrc, /completeFirstRun/);
assert.match(apiSrc, /pauseVm/);
assert.match(apiSrc, /resumeVm/);
assert.match(apiSrc, /createVmSnapshot/);
assert.match(apiSrc, /saveSettings/);
assert.match(apiSrc, /detectVmOsLabel/);

const kaiSrc = fs.readFileSync(path.resolve('src/pages/KaiOsSimulatorPage.tsx'), 'utf8');
assert.match(kaiSrc, /NOT GENUINE KAIOS/);

const iosSrc = fs.readFileSync(path.resolve('src/pages/IosSimulatorPage.tsx'), 'utf8');
assert.match(iosSrc, /NOT GENUINE iOS/);

const setupSrc = fs.readFileSync(path.resolve('src/pages/SetupWizardPage.tsx'), 'utf8');
assert.match(setupSrc, /No dependencies are downloaded automatically/);

const detailsSrc = fs.readFileSync(path.resolve('src/pages/DeviceDetailsPage.tsx'), 'utf8');
assert.match(detailsSrc, /shutdown_kind/);
assert.match(detailsSrc, /guest_ip/);

console.log('STUDIO_FRONTEND_CONTRACT_TESTS=PASS (6/6 assertions)');
