import type { AppState } from './types';
import { demoState } from './demo';

const PRODUCT_LABELS: Record<string, string> = {
  'claude-code': 'Claude Code',
  codex: 'Codex',
  opencode: 'OpenCode',
  qoder: 'Qoder',
  antigravity: 'Antigravity',
};

export function productLabel(id: string): string {
  return PRODUCT_LABELS[id] ?? id;
}

export function productIds(adapters: AppState['adapters']): string[] {
  return [...new Set(adapters.map((adapter) => adapter.product))];
}

export async function loadState(): Promise<AppState> {
  if (typeof window !== 'undefined' && window.__TAURI_INTERNALS__) {
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke<AppState>('get_state');
  }
  return demoState;
}
