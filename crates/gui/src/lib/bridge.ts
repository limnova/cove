import type { AppState } from './types';
import { demoState } from './demo';

const PRODUCT_META: Record<string, { label: string; blurb: string }> = {
  'claude-code': { label: 'Claude Code', blurb: 'Anthropic terminal agent' },
  codex: { label: 'Codex', blurb: 'OpenAI coding agent' },
  opencode: { label: 'OpenCode', blurb: 'Open-source coding agent' },
  qoder: { label: 'Qoder', blurb: 'Agentic IDE' },
  antigravity: { label: 'Antigravity', blurb: 'Agent-first IDE' },
};

export function productLabel(id: string): string {
  return PRODUCT_META[id]?.label ?? id;
}

export function productBlurb(id: string): string {
  return PRODUCT_META[id]?.blurb ?? '';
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
