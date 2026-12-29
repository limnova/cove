import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const read = (rel) => readFileSync(join(root, rel), 'utf8');

const workspace = read('Cargo.toml').match(
  /\[workspace\.package\][\s\S]*?version\s*=\s*"([^"]+)"/,
)?.[1];
const coreCargo = read('crates/core/Cargo.toml');
const cliCargo = read('crates/cli/Cargo.toml');
const guiPkg = JSON.parse(read('crates/gui/package.json')).version;
const tauri = JSON.parse(read('crates/gui/src-tauri/tauri.conf.json')).version;
const guiCargo = read('crates/gui/src-tauri/Cargo.toml').match(
  /^version\s*=\s*"([^"]+)"/m,
)?.[1];

const versions = { workspace, guiPkg, tauri, guiCargo };
const missing = Object.entries(versions).filter(([, value]) => !value);
const workspaceInherited =
  coreCargo.includes('version.workspace = true') &&
  cliCargo.includes('version.workspace = true');
const distinct = new Set(Object.values(versions));

if (missing.length > 0 || !workspaceInherited || distinct.size !== 1) {
  console.error('Version mismatch:', versions, { workspaceInherited });
  process.exit(1);
}
console.log(`versions in sync: ${workspace}`);
