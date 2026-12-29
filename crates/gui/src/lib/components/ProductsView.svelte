<script lang="ts">
  import { onMount } from 'svelte';
  import { fly } from 'svelte/transition';
  import { launchLine, resolveProfile } from '../binding';
  import { productBlurb, productIds, productLabel } from '../bridge';
  import { applyProfile, launchProduct, listSnapshots, rollbackProject } from '../actions';
  import type { AppState, ApplyResult, Edition, RollbackResult, SnapshotInfo } from '../types';

  let { state: workspace }: { state: AppState } = $props();

  let adapters = $derived(workspace.adapters);
  let productList = $derived(productIds(adapters));
  let selectedId = $state('');
  let currentId = $derived(productList.includes(selectedId) ? selectedId : (productList[0] ?? ''));
  let edition = $state<Edition>('cli');
  let active = $derived(adapters.find((a) => a.product === currentId && a.edition === edition) ?? null);
  let boundProfile = $derived(resolveProfile(workspace, workspace.cwd));
  let applying = $state(false);
  let launching = $state(false);
  let rolling = $state(false);
  let snapshots = $state<SnapshotInfo[]>([]);
  let outcome = $state<{ key: string; result?: ApplyResult; error?: string; launched?: boolean } | null>(null);
  let rollback = $state<{ key: string; result?: RollbackResult; error?: string } | null>(null);
  let sheetKey = $derived(`${currentId}-${edition}`);
  let shownOutcome = $derived(outcome && outcome.key === sheetKey ? outcome : null);
  let shownRollback = $derived(rollback && rollback.key === sheetKey ? rollback : null);
  let lastSnapshot = $derived(snapshots.length ? snapshots[snapshots.length - 1] : null);

  onMount(refreshSnapshots);

  async function refreshSnapshots() {
    try {
      snapshots = await listSnapshots();
    } catch {
      snapshots = [];
    }
  }

  function message(cause: unknown): string {
    return cause instanceof Error ? cause.message : String(cause);
  }

  async function applyNow() {
    const key = sheetKey;
    applying = true;
    outcome = null;
    rollback = null;
    try {
      outcome = { key, result: await applyProfile(currentId, edition) };
      await refreshSnapshots();
    } catch (cause) {
      outcome = { key, error: message(cause) };
    } finally {
      applying = false;
    }
  }

  async function launchNow() {
    const key = sheetKey;
    launching = true;
    outcome = null;
    rollback = null;
    try {
      outcome = { key, result: await launchProduct(currentId, edition), launched: true };
      await refreshSnapshots();
    } catch (cause) {
      outcome = { key, error: message(cause) };
    } finally {
      launching = false;
    }
  }

  async function undoNow() {
    const key = sheetKey;
    rolling = true;
    rollback = null;
    outcome = null;
    try {
      rollback = { key, result: await rollbackProject() };
      await refreshSnapshots();
    } catch (cause) {
      rollback = { key, error: message(cause) };
    } finally {
      rolling = false;
    }
  }

  function formatTime(ms: number): string {
    return new Date(ms).toLocaleString();
  }

  function withHome(path: string | null): string {
    return path ? `~/${path}` : '—';
  }
</script>

<div class="view-head">
  <div>
    <div class="eyebrow">ADAPTERS</div>
    <h1>Products</h1>
    <p class="lede">Where each agent keeps its native configuration, and how Cove reaches it.</p>
  </div>
  <span class="pill mono">5 products · 10 editions</span>
</div>

<div class="split">
  <div class="list card" role="tablist" aria-label="Products">
    {#each productList as id (id)}
      <button
        class={{ item: true, active: currentId === id }}
        role="tab"
        aria-selected={currentId === id}
        onclick={() => (selectedId = id)}
      >
        <span class="item-name">{productLabel(id)}</span>
        <span class="item-blurb">{productBlurb(id)}</span>
        <span class="item-eds">
          {#each adapters.filter((a) => a.product === id) as adapter (adapter.edition)}
            <span class={{ ed: true, accent: adapter.launch !== null }}>{adapter.edition}</span>
          {/each}
        </span>
      </button>
    {/each}
  </div>

  <div class="detail">
    {#if active}
      <div class="card sheet" in:fly={{ y: 8, duration: 220 }}>
        <header class="sheet-head">
          <div>
            <div class="eyebrow">PRODUCT</div>
            <h2>{productLabel(currentId)}</h2>
          </div>

          <div class="seg" style="--idx: {edition === 'cli' ? 0 : 1}">
            <span class="seg-thumb"></span>
            <button class={{ on: edition === 'cli' }} onclick={() => (edition = 'cli')}>CLI</button>
            <button class={{ on: edition === 'app' }} onclick={() => (edition = 'app')}>App</button>
          </div>
        </header>

        {#key `${currentId}-${edition}`}
          <div class="sheet-body" in:fly={{ x: 6, duration: 180 }}>
            <dl class="kv">
              <div class="row">
                <dt>Launch</dt>
                <dd>
                  {#if active.launch}
                    <span class="code mono">{launchLine(active.launch)}</span>
                  {:else}
                    <span class="dim">Opened from the desktop app</span>
                  {/if}
                </dd>
              </div>
              <div class="row">
                <dt>User config</dt>
                <dd class="mono value">{withHome(active.userConfig)}</dd>
              </div>
              <div class="row">
                <dt>Project MCP</dt>
                <dd class="mono value">{withHome(active.projectMcp)}</dd>
              </div>
              <div class="row">
                <dt>Project settings</dt>
                <dd class="mono value">{withHome(active.projectSettings)}</dd>
              </div>
              <div class="row">
                <dt>Project skills</dt>
                <dd class="mono value">{withHome(active.projectSkills)}</dd>
              </div>
            </dl>

            <footer class="source">
              <span class="eyebrow">VERIFIED AGAINST</span>
              <p>{active.source}</p>
            </footer>

            <div class="apply">
              <p class="apply-text">
                {#if boundProfile}
                  Write profile <strong>{boundProfile.name}</strong> into this product's native files
                  for <span class="mono">{workspace.cwd}</span>.
                {:else}
                  No profile is bound to <span class="mono">{workspace.cwd}</span>.
                {/if}
              </p>
              <div class="actions">
                <button
                  class="btn ghost"
                  onclick={launchNow}
                  disabled={!boundProfile || !active.launch || applying || launching}
                  title={active.launch ? `Open ${launchLine(active.launch)} in a new terminal` : 'Open this app manually'}
                >
                  {launching ? 'Launching…' : 'Launch'}
                </button>
                <button
                  class="btn primary"
                  onclick={applyNow}
                  disabled={!boundProfile || applying || launching}
                >
                  {applying ? 'Applying…' : 'Apply to project'}
                </button>
              </div>
            </div>

            {#if shownOutcome?.error}
              <div class="form-error apply-feedback" role="alert">{shownOutcome.error}</div>
            {/if}
            {#if shownOutcome?.result}
              {#if shownOutcome.launched && active.launch}
                <div class="apply-feedback mono ok">launched {launchLine(active.launch)} in a new terminal</div>
              {/if}
              <div class="apply-feedback apply-result">
                {#if shownOutcome.result.files.length}
                  {#each shownOutcome.result.files as file (file)}
                    <div class="mono ok">wrote {file}</div>
                  {/each}
                {:else}
                  <div class="muted">Nothing to write for this profile.</div>
                {/if}
                {#each shownOutcome.result.warnings as warning (warning)}
                  <div class="mono warn">warning: {warning}</div>
                {/each}
              </div>
            {/if}

            {#if lastSnapshot}
              <div class="undo">
                <p class="undo-text">
                  {snapshots.length} saved {snapshots.length === 1 ? 'snapshot' : 'snapshots'} for
                  <span class="mono">{workspace.cwd}</span>. Last: {lastSnapshot.profile}
                  <span class="dot">·</span> {formatTime(lastSnapshot.createdAtMs)}
                </p>
                <button class="btn ghost" onclick={undoNow} disabled={rolling || applying || launching}>
                  {rolling ? 'Restoring…' : 'Undo last apply'}
                </button>
              </div>
            {/if}

            {#if shownRollback?.error}
              <div class="form-error apply-feedback" role="alert">{shownRollback.error}</div>
            {/if}
            {#if shownRollback?.result}
              <div class="apply-feedback apply-result">
                <div class="mono ok">
                  rolled back snapshot {shownRollback.result.snapshotId} (profile {shownRollback.result.profile})
                </div>
                {#each shownRollback.result.restored as file (file)}
                  <div class="mono muted">restored {file}</div>
                {/each}
                {#each shownRollback.result.removed as file (file)}
                  <div class="mono muted">removed {file}</div>
                {/each}
              </div>
            {/if}
          </div>
        {/key}
      </div>
    {/if}
  </div>
</div>

<style>
  .split {
    display: grid;
    grid-template-columns: 250px minmax(0, 1fr);
    gap: 20px;
    align-items: start;
  }

  .list {
    display: flex;
    flex-direction: column;
    padding: 6px;
    gap: 2px;
  }

  .item {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
    padding: 11px 12px 11px 14px;
    border-radius: var(--r-sm);
    text-align: left;
    transition:
      background-color var(--t-fast) var(--e-out),
      transform 90ms var(--e-out);
  }

  .item::before {
    content: '';
    position: absolute;
    left: 4px;
    top: 12px;
    bottom: 12px;
    width: 2px;
    border-radius: 2px;
    background: var(--c-accent);
    transform: scaleY(0);
    transition: transform var(--t-base) var(--e-spring);
  }

  .item:hover {
    background: var(--c-surface-2);
  }

  .item:active {
    transform: scale(0.985);
  }

  .item.active {
    background: var(--c-accent-soft);
  }

  .item.active::before {
    transform: scaleY(1);
  }

  .item-name {
    font-size: var(--text-base);
    font-weight: 600;
    letter-spacing: -0.01em;
  }

  .item.active .item-name {
    color: var(--c-accent);
  }

  .item-blurb {
    font-size: var(--text-xs);
    color: var(--c-ink-2);
  }

  .item-eds {
    display: flex;
    gap: 5px;
    margin-top: 6px;
  }

  .ed {
    padding: 0 5px;
    border-radius: 4px;
    background: var(--c-surface-2);
    font-family: var(--font-mono);
    font-size: 9.5px;
    letter-spacing: 0.07em;
    text-transform: uppercase;
    color: var(--c-ink-3);
  }

  .item.active .ed {
    background: var(--c-surface);
  }

  .ed.accent {
    color: var(--c-accent);
  }

  .sheet {
    overflow: hidden;
  }

  .sheet-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 20px 22px 18px;
    border-bottom: 1px solid var(--c-line);
  }

  .sheet-head h2 {
    margin-top: 4px;
    font-size: var(--text-2xl);
    letter-spacing: -0.03em;
  }

  .seg {
    position: relative;
    display: grid;
    grid-template-columns: 1fr 1fr;
    width: 148px;
    padding: 3px;
    border-radius: 9px;
    background: var(--c-surface-2);
  }

  .seg-thumb {
    position: absolute;
    top: 3px;
    left: 3px;
    width: calc(50% - 3px);
    height: calc(100% - 6px);
    border-radius: 6px;
    background: var(--c-surface);
    box-shadow: var(--shadow-1);
    transform: translateX(calc(var(--idx) * 100%));
    transition: transform 260ms var(--e-spring);
  }

  .seg button {
    position: relative;
    z-index: 1;
    height: 28px;
    font-size: var(--text-xs);
    font-weight: 600;
    letter-spacing: 0.02em;
    color: var(--c-ink-2);
    transition: color var(--t-fast) var(--e-out);
  }

  .seg button.on {
    color: var(--c-ink);
  }

  .sheet-body {
    padding: 8px 22px 20px;
  }

  .kv {
    margin: 0;
  }

  .row {
    display: grid;
    grid-template-columns: 140px minmax(0, 1fr);
    align-items: baseline;
    gap: 16px;
    padding: 12px 0;
  }

  .row + .row {
    border-top: 1px solid var(--c-line);
  }

  .row dt {
    font-size: var(--text-sm);
    color: var(--c-ink-2);
  }

  .row dd {
    margin: 0;
    min-width: 0;
    font-size: var(--text-sm);
  }

  .value {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .code {
    display: inline-block;
    padding: 2px 8px;
    border-radius: var(--r-sm);
    background: var(--c-surface-2);
    font-size: var(--text-xs);
    color: var(--c-ink);
  }

  .dim {
    color: var(--c-ink-3);
  }

  .source {
    margin-top: 14px;
    padding-top: 14px;
    border-top: 1px dashed var(--c-line);
  }

  .source p {
    margin-top: 4px;
    font-size: var(--text-xs);
    color: var(--c-ink-2);
    line-height: 1.55;
  }

  .apply {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    margin-top: 16px;
    padding-top: 16px;
    border-top: 1px solid var(--c-line);
  }

  .apply-text {
    font-size: var(--text-sm);
    color: var(--c-ink-2);
    line-height: 1.5;
  }

  .apply-text strong {
    color: var(--c-ink);
    font-weight: 600;
  }

  .actions {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .apply-feedback {
    margin-top: 12px;
  }

  .apply-feedback.ok {
    color: var(--c-ok);
  }

  .undo {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    margin-top: 16px;
    padding-top: 16px;
    border-top: 1px solid var(--c-line);
  }

  .undo-text {
    font-size: var(--text-xs);
    color: var(--c-ink-2);
    line-height: 1.55;
  }

  .dot {
    color: var(--c-ink-3);
  }

  @media (max-width: 640px) {
    .apply,
    .undo {
      flex-direction: column;
      align-items: flex-start;
    }
  }

  .apply-result {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: var(--text-xs);
    padding: 10px 12px;
    border-radius: var(--r-sm);
    background: var(--c-surface-2);
  }

  .apply-result .ok {
    color: var(--c-ok);
  }

  .apply-result .warn {
    color: var(--c-warn);
  }

  @media (max-width: 980px) {
    .split {
      grid-template-columns: 1fr;
    }
  }
</style>
