import assert from 'node:assert/strict';
import { test } from 'node:test';
import { requiresBuild } from './ci-changes.mjs';

test('only documentation skips compilation; workflows, packaged licenses and preview code are checked', () => {
  assert.equal(requiresBuild(['README.md', 'AGENTS.md', 'docs/v0.2.1/plan.md']), false);
  for (const file of ['docs/vendor/mantine/llms.txt', '.github/workflows/ci.yml', 'COPYING.md', 'resources/PROJECT-LICENSE.md', 'docs/preview/preview.jsx', 'src/App.tsx', 'src-tauri/Cargo.toml', 'packaging/windows/installer.nsi']) {
    assert.equal(requiresBuild(['docs/v0.2.1/ledger.md', file]), true, file);
  }
  assert.equal(requiresBuild(['src/removed.ts', 'docs/removed.md']), true);
});
