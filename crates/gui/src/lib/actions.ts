import type {
  AppState,
  ApplyResult,
  DoctorIssue,
  McpServer,
  Profile,
  Provider,
  RollbackResult,
  SnapshotInfo,
} from './types';
import { resolveProfile } from './binding';
import { demoState } from './demo';

export interface ProfileDraft {
  originalName: string | null;
  name: string;
  provider: Provider | null;
  skills: string[];
  mcp: McpServer[];
}

function isDesktop(): boolean {
  return typeof window !== 'undefined' && Boolean(window.__TAURI_INTERNALS__);
}

async function call(name: string, args?: Record<string, unknown>): Promise<AppState> {
  if (isDesktop()) {
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke<AppState>(name, args);
  }
  return demoCall(name, args);
}

export function saveProfile(input: ProfileDraft): Promise<AppState> {
  return call('save_profile', { input });
}

export function deleteProfile(name: string): Promise<AppState> {
  return call('delete_profile', { name });
}

export function bindDirectory(path: string, profile: string): Promise<AppState> {
  return call('bind_directory', { path, profile });
}

export function unbindDirectory(path: string): Promise<AppState> {
  return call('unbind_directory', { path });
}

export async function applyProfile(product: string, edition: string): Promise<ApplyResult> {
  if (isDesktop()) {
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke<ApplyResult>('apply_profile', { product, edition });
  }
  return demoApply(product, edition);
}

export async function launchProduct(product: string, edition: string): Promise<ApplyResult> {
  if (isDesktop()) {
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke<ApplyResult>('launch_product', { product, edition });
  }
  return demoApply(product, edition);
}

export async function rollbackProject(): Promise<RollbackResult> {
  if (isDesktop()) {
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke<RollbackResult>('rollback_project');
  }
  return demoRollback();
}

export async function listSnapshots(): Promise<SnapshotInfo[]> {
  if (isDesktop()) {
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke<SnapshotInfo[]>('list_snapshots');
  }
  return demoSnapshots.map((snapshot) => ({ ...snapshot, files: [...snapshot.files] }));
}

export async function runDoctor(): Promise<DoctorIssue[]> {
  if (isDesktop()) {
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke<DoctorIssue[]>('run_doctor');
  }
  return [];
}

function demoApply(product: string, edition: string): ApplyResult {
  const adapter = demo.adapters.find((a) => a.product === product && a.edition === edition);
  if (!adapter) throw new Error(`unknown product edition ${product}/${edition}`);
  const profile = resolveProfile(demo, demo.cwd);
  if (!profile) throw new Error('no profile bound to this directory');
  const files: string[] = [];
  const warnings: string[] = [];
  if (profile.mcp.length && adapter.projectMcp) files.push(adapter.projectMcp);
  if (profile.provider) {
    if (adapter.projectSettings) {
      if (!files.includes(adapter.projectSettings)) files.push(adapter.projectSettings);
    } else warnings.push(`${product}: provider settings are not written by Cove; configure them natively.`);
  }
  if (profile.skills.length) {
    if (adapter.projectSkills) files.push(adapter.projectSkills);
    else warnings.push(`${product}: project skills are not supported yet.`);
  }
  if (files.length === 0) return { files, warnings, snapshotId: null };
  const now = Date.now();
  const snapshot: SnapshotInfo = {
    id: String(now),
    createdAtMs: now,
    product,
    edition: adapter.edition,
    profile: profile.name,
    files: [...files],
  };
  demoSnapshots.push(snapshot);
  return { files, warnings, snapshotId: snapshot.id };
}

const demoSnapshots: SnapshotInfo[] = [];

function demoRollback(): RollbackResult {
  const snapshot = demoSnapshots.pop();
  if (!snapshot) throw new Error(`no apply snapshot found for ${demo.cwd}`);
  return {
    snapshotId: snapshot.id,
    profile: snapshot.profile,
    product: snapshot.product,
    restored: [...snapshot.files],
    removed: [],
  };
}

/* ---- Browser demo fallback: mirrors cove_core::ops on in-memory data ---- */

let demo: AppState = structuredClone(demoState);

function cleanDir(path: string): string {
  return path.trim().replace(/[\\/]+\.?$/, '');
}

function demoCall(name: string, args: Record<string, unknown> = {}): AppState {
  switch (name) {
    case 'save_profile': {
      const input = args.input as ProfileDraft;
      const trimmedName = input.name.trim();
      if (!trimmedName) throw new Error('profile name cannot be empty');
      const profile: Profile = {
        name: trimmedName,
        provider: input.provider,
        skills: input.skills.map((s) => s.trim()).filter(Boolean),
        mcp: input.mcp,
      };
      if (input.originalName) {
        const index = demo.profiles.findIndex((p) => p.name === input.originalName);
        if (index < 0) throw new Error(`profile \`${input.originalName}\` not found`);
        if (profile.name !== input.originalName && demo.profiles.some((p) => p.name === profile.name)) {
          throw new Error(`profile \`${profile.name}\` already exists`);
        }
        if (profile.name !== input.originalName) {
          for (const binding of demo.bindings) {
            if (binding.profile === input.originalName) binding.profile = profile.name;
          }
        }
        demo.profiles[index] = profile;
      } else {
        if (demo.profiles.some((p) => p.name === profile.name)) {
          throw new Error(`profile \`${profile.name}\` already exists`);
        }
        demo.profiles.push(profile);
      }
      break;
    }
    case 'delete_profile': {
      const profileName = args.name as string;
      if (demo.bindings.some((b) => b.profile === profileName)) {
        throw new Error(`profile \`${profileName}\` is still bound to a directory`);
      }
      const before = demo.profiles.length;
      demo.profiles = demo.profiles.filter((p) => p.name !== profileName);
      if (demo.profiles.length === before) throw new Error(`profile \`${profileName}\` not found`);
      break;
    }
    case 'bind_directory': {
      const path = cleanDir(args.path as string);
      const profileName = args.profile as string;
      if (!path) throw new Error('directory path cannot be empty');
      if (!demo.profiles.some((p) => p.name === profileName)) {
        throw new Error(`profile \`${profileName}\` not found`);
      }
      demo.bindings = demo.bindings.filter((b) => cleanDir(b.path).toLowerCase() !== path.toLowerCase());
      demo.bindings.push({ path, profile: profileName });
      break;
    }
    case 'unbind_directory': {
      const path = cleanDir(args.path as string);
      const before = demo.bindings.length;
      demo.bindings = demo.bindings.filter((b) => cleanDir(b.path).toLowerCase() !== path.toLowerCase());
      if (demo.bindings.length === before) throw new Error(`directory ${path} is not bound`);
      break;
    }
    default:
      throw new Error(`unknown action ${name}`);
  }
  return structuredClone(demo);
}
