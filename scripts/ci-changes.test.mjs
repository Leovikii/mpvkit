import assert from 'node:assert/strict';
import { test } from 'node:test';
import { requiresBuild, requiresInstaller } from './ci-changes.mjs';

test('only documentation skips compilation; workflows, packaged licenses and preview code are checked', () => {
  assert.equal(requiresBuild(['README.md', 'docs/assets/screenshot.png', 'AGENTS.md', 'docs/v0.2.2/plan.md']), false);
  for (const file of ['docs/vendor/mantine/llms.txt', '.github/workflows/ci.yml', 'COPYING.md', 'resources/PROJECT-LICENSE.md', 'docs/preview/preview.jsx', 'src/App.tsx', 'src-tauri/Cargo.toml', 'packaging/windows/installer.nsi']) {
    assert.equal(requiresBuild(['docs/v0.2.2/ledger.md', file]), true, file);
  }
  assert.equal(requiresBuild(['src/removed.ts', 'docs/removed.md']), true);
});

test('installer checks cover both sides of a move and all packaging inputs', () => {
  assert.equal(requiresInstaller(['src/App.tsx','docs/assets/icon.png','src-tauri/src/setup.rs']), false);
  for(const file of ['package.json','src-tauri/tauri.conf.json','src-tauri/Cargo.toml','packaging/windows/installer.nsi',
    'src-tauri/src/updates.rs','src-tauri/src/updates/download_tests.rs','src/app-updates.tsx','scripts/build-windows.mjs',
    'scripts/test-windows-installer.mjs','.github/workflows/ci.yml']) {
    assert(requiresInstaller([file,'docs/moved.md']), file);
    assert(requiresBuild([file]),file);
  }
});
