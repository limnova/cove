<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { fly } from 'svelte/transition';
  import Icon from '../ui/Icon.svelte';
  import CopyButton from '../ui/CopyButton.svelte';
  import BindDialog from './BindDialog.svelte';
  import { launchLine, resolveProfile } from '../binding';
  import { productBlurb, productIds, productLabel } from '../bridge';
  import { applyProfile, launchProduct, listSnapshots, rollbackProject } from '../actions';
  import type { AppState, ApplyResult, Edition, RollbackResult, SnapshotInfo } from '../types';

  let {
    state: workspace,
    focusProduct = '',
    onsaved,
  }: {
    state: AppState;
    focusProduct?: string;
    onsaved: (next: AppState) => void;
  } = $props();

  let adapters = $derived(workspace.adapters);
  let productList = $derived(productIds(adapters));
  let selectedId = $state(
    untrack(() =>
      focusProduct && workspace.adapters.some((adapter) => adapter.product === focusProduct)
        ? focusProduct
        : '',
    ),
  );
  let currentId = $derived(productList.includes(selectedId) ? selectedId : (productList[0] ?? ''));
  let currentIndex = $derived(productList.indexOf(currentId));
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
  let bindSeq = 0;
  let bindOpen = $state<{ key: number } | null>(null);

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

  function onTabKey(event: KeyboardEvent, index: number) {
    const last = productList.length - 1;
    let nextIndex = -1;
    if (event.key === 'ArrowDown') nextIndex = index === last ? 0 : index + 1;
    else if (event.key === 'ArrowUp') nextIndex = index === 0 ? last : index - 1;
    else if (event.key === 'Home') nextIndex = 0;
    else if (event.key === 'End') nextIndex = last;
    if (nextIndex < 0) return;
    event.preventDefault();
    const next = productList[nextIndex];
    if (!next) return;
    selectedId = next;
    document.getElementById(`product-tab-${nextIndex}`)?.focus();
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

  function homePath(path: string): string {
    return `~/${path.replace(/^[\\/]+/, '')}`;
  }

  function projectPath(path: string | null): string | null {
    if (!path) return null;
    return `./${path.replace(/^[\\/]+/, '')}`;
  }

  function fullProjectPath(path: string): string {
    const separator = workspace.cwd.includes('\\') ? '\\' : '/';
    return `${workspace.cwd.replace(/[\\/]+$/, '')}${separator}${path.replace(/^[\\/]+/, '')}`;
  }
</script>

<div class="view-head">
  <div>
    <div class="eyebrow">ADAPTERS</div>
    <h1>Products</h1>
    <p class="lede">Where each agent keeps its native configuration, and how Cove reaches it.</p>
  </div>
  <span class="pill mono">{productList.length} products · {adapters.length} editions</span>
</div>

<div class="grid grid-cols-[250px_minmax(0,1fr)] items-start gap-5 max-[980px]:grid-cols-1">
  <div class="card flex flex-col gap-0.5 p-1.5" role="tablist" aria-label="Products" aria-orientation="vertical">
    {#each productList as id, index (id)}
      <button
        id={`product-tab-${index}`}
        class={['rail-item group flex flex-col items-start gap-0.5 rounded-sm py-[11px] pr-3 pl-3.5 text-left', currentId === id && 'active']}
        role="tab"
        aria-selected={currentId === id}
        aria-controls="product-detail"
        tabindex={currentId === id ? 0 : -1}
        onclick={() => (selectedId = id)}
        onkeydown={(event) => onTabKey(event, index)}
      >
        <span class="text-base font-semibold tracking-[-0.01em] group-[.active]:text-accent">{productLabel(id)}</span>
        <span class="text-xs text-ink-2">{productBlurb(id)}</span>
        <span class="mt-1.5 flex gap-1">
          {#each adapters.filter((a) => a.product === id) as adapter (adapter.edition)}
            <span
              class="rounded-[4px] bg-surface-2 px-[5px] font-mono text-[9.5px] tracking-[0.07em] uppercase group-[.active]:bg-surface {adapter.launch !== null
                ? 'text-accent'
                : 'text-ink-3'}"
            >
              {adapter.edition}
            </span>
          {/each}
        </span>
      </button>
    {/each}
  </div>

  <div
    class="min-w-0"
    id="product-detail"
    role="tabpanel"
    aria-labelledby={currentIndex >= 0 ? `product-tab-${currentIndex}` : undefined}
  >
    {#if active}
      <div class="card overflow-hidden" in:fly={{ y: 8, duration: 220 }}>
        <header class="flex items-center justify-between gap-4 border-b border-line px-[22px] pt-5 pb-[18px]">
          <div>
            <div class="eyebrow">PRODUCT</div>
            <h2 class="mt-1 text-2xl tracking-[-0.03em]">{productLabel(currentId)}</h2>
          </div>

          <div class="seg w-[148px]" role="group" aria-label="Edition" style="--idx: {edition === 'cli' ? 0 : 1}; --count: 2">
            <span class="seg-thumb"></span>
            <button
              type="button"
              class={{ on: edition === 'cli' }}
              aria-pressed={edition === 'cli'}
              onclick={() => (edition = 'cli')}
            >
              CLI
            </button>
            <button
              type="button"
              class={{ on: edition === 'app' }}
              aria-pressed={edition === 'app'}
              onclick={() => (edition = 'app')}
            >
              App
            </button>
          </div>
        </header>

        {#key sheetKey}
          <div class="px-[22px] pt-2 pb-5" in:fly={{ y: 6, duration: 180 }}>
            <dl class="m-0 divide-y divide-line">
              <div class="grid grid-cols-[140px_minmax(0,1fr)] items-center gap-4 py-[9px]">
                <dt class="text-sm text-ink-2">Launch</dt>
                <dd class="m-0 min-w-0 text-sm">
                  {#if active.launch}
                    <span class="flex min-w-0 items-center gap-1.5">
                      <span class="mono inline-block min-w-0 truncate rounded-sm bg-surface-2 px-2 py-0.5 text-xs text-ink">{launchLine(active.launch)}</span>
                      <CopyButton value={launchLine(active.launch)} label="Copy command" />
                    </span>
                  {:else}
                    <span class="text-ink-3">Open from the desktop app</span>
                  {/if}
                </dd>
              </div>
              <div class="grid grid-cols-[140px_minmax(0,1fr)] items-center gap-4 py-[9px]">
                <dt class="text-sm text-ink-2">User config</dt>
                <dd class="m-0 min-w-0 text-sm">
                  <span class="flex min-w-0 items-center gap-1.5">
                    <span class="mono min-w-0 truncate" title={homePath(active.userConfig)}>{homePath(active.userConfig)}</span>
                    <CopyButton value={homePath(active.userConfig)} label="Copy user config path" />
                  </span>
                </dd>
              </div>
              <div class="grid grid-cols-[140px_minmax(0,1fr)] items-center gap-4 py-[9px]">
                <dt class="text-sm text-ink-2">Project MCP</dt>
                <dd class="m-0 min-w-0 text-sm">
                  {#if active.projectMcp}
                    <span class="flex min-w-0 items-center gap-1.5">
                      <span class="mono min-w-0 truncate" title={fullProjectPath(active.projectMcp)}>{projectPath(active.projectMcp)}</span>
                      <CopyButton value={fullProjectPath(active.projectMcp)} label="Copy project MCP path" />
                    </span>
                  {:else}
                    <span class="text-ink-3">Not written by Cove</span>
                  {/if}
                </dd>
              </div>
              <div class="grid grid-cols-[140px_minmax(0,1fr)] items-center gap-4 py-[9px]">
                <dt class="text-sm text-ink-2">Project settings</dt>
                <dd class="m-0 min-w-0 text-sm">
                  {#if active.projectSettings}
                    <span class="flex min-w-0 items-center gap-1.5">
                      <span class="mono min-w-0 truncate" title={fullProjectPath(active.projectSettings)}>{projectPath(active.projectSettings)}</span>
                      <CopyButton value={fullProjectPath(active.projectSettings)} label="Copy project settings path" />
                    </span>
                  {:else}
                    <span class="text-ink-3">Not written by Cove</span>
                  {/if}
                </dd>
              </div>
              <div class="grid grid-cols-[140px_minmax(0,1fr)] items-center gap-4 py-[9px]">
                <dt class="text-sm text-ink-2">Project skills</dt>
                <dd class="m-0 min-w-0 text-sm">
                  {#if active.projectSkills}
                    <span class="flex min-w-0 items-center gap-1.5">
                      <span class="mono min-w-0 truncate" title={fullProjectPath(active.projectSkills)}>{projectPath(active.projectSkills)}</span>
                      <CopyButton value={fullProjectPath(active.projectSkills)} label="Copy project skills path" />
                    </span>
                  {:else}
                    <span class="text-ink-3">Not written by Cove</span>
                  {/if}
                </dd>
              </div>
            </dl>
            <p class="mt-1.5 text-xs text-ink-3">
              Project paths are relative to <span class="mono">{workspace.cwd}</span>.
            </p>

            <footer class="mt-3.5 border-t border-dashed border-line pt-3.5">
              <span class="eyebrow">VERIFIED AGAINST</span>
              <p class="mt-1 text-xs leading-[1.55] text-ink-2">{active.source}</p>
            </footer>

            <div class="mt-4 flex items-center justify-between gap-4 border-t border-line pt-4 max-[640px]:flex-col max-[640px]:items-start">
              {#if boundProfile}
                <p class="text-sm leading-[1.5] text-ink-2">
                  Write profile <strong class="font-semibold text-ink">{boundProfile.name}</strong> into this product's native files
                  for <span class="mono">{workspace.cwd}</span>.
                </p>
                <div class="flex flex-none items-center gap-2">
                  <button
                    type="button"
                    class="btn ghost"
                    onclick={launchNow}
                    disabled={!active.launch || applying || launching}
                    title={active.launch ? `Open ${launchLine(active.launch)} in a new terminal` : 'Open this app manually'}
                  >
                    {launching ? 'Launching…' : 'Launch'}
                  </button>
                  <button
                    type="button"
                    class="btn primary"
                    onclick={applyNow}
                    disabled={applying || launching}
                  >
                    {applying ? 'Applying…' : 'Apply to project'}
                  </button>
                </div>
              {:else}
                <p class="text-sm leading-[1.5] text-ink-2">
                  No profile is bound to <span class="mono">{workspace.cwd}</span>. Bind a directory to
                  enable Apply and Launch.
                </p>
                <div class="flex flex-none items-center gap-2">
                  <button type="button" class="btn ghost" onclick={() => (bindOpen = { key: ++bindSeq })}>
                    <Icon name="plus" size={13} /> Bind directory
                  </button>
                </div>
              {/if}
            </div>

            {#if shownOutcome?.error}
              <div class="form-error mt-3" role="alert">{shownOutcome.error}</div>
            {/if}
            {#if shownOutcome?.result}
              {#if shownOutcome.launched && active.launch}
                <div class="mono mt-3 text-ok" role="status">launched {launchLine(active.launch)} in a new terminal</div>
              {/if}
              <div class="mt-3 flex flex-col gap-1 rounded-sm bg-surface-2 px-3 py-2.5 text-xs">
                {#if shownOutcome.result.files.length}
                  {#each shownOutcome.result.files as file (file)}
                    <div class="mono text-ok">wrote {file}</div>
                  {/each}
                {:else}
                  <div class="muted">Nothing to write for this profile.</div>
                {/if}
                {#each shownOutcome.result.warnings as warning (warning)}
                  <div class="mono text-warn">warning: {warning}</div>
                {/each}
              </div>
            {/if}

            {#if lastSnapshot}
              <div class="mt-4 flex items-center justify-between gap-4 border-t border-line pt-4 max-[640px]:flex-col max-[640px]:items-start">
                <p class="text-xs leading-[1.55] text-ink-2">
                  {snapshots.length} saved snapshot{snapshots.length === 1 ? '' : 's'} for
                  <span class="mono">{workspace.cwd}</span>. Last: {lastSnapshot.profile}
                  <span class="text-ink-3">·</span> {productLabel(lastSnapshot.product)} ({lastSnapshot.edition.toUpperCase()})
                  <span class="text-ink-3">·</span> {formatTime(lastSnapshot.createdAtMs)}
                </p>
                <button
                  type="button"
                  class="btn ghost"
                  onclick={undoNow}
                  disabled={rolling || applying || launching}
                >
                  {rolling ? 'Restoring…' : 'Undo last apply'}
                </button>
              </div>
            {/if}

            {#if shownRollback?.error}
              <div class="form-error mt-3" role="alert">{shownRollback.error}</div>
            {/if}
            {#if shownRollback?.result}
              <div class="mt-3 flex flex-col gap-1 rounded-sm bg-surface-2 px-3 py-2.5 text-xs" role="status">
                <div class="mono text-ok">
                  rolled back snapshot {shownRollback.result.snapshotId} (profile {shownRollback.result.profile})
                </div>
                {#each shownRollback.result.restored as file (file)}
                  <div class="mono text-ink-2">restored {file}</div>
                {/each}
                {#each shownRollback.result.removed as file (file)}
                  <div class="mono text-ink-2">removed {file}</div>
                {/each}
              </div>
            {/if}
          </div>
        {/key}
      </div>
    {/if}
  </div>
</div>

{#if bindOpen}
  {#key bindOpen.key}
    <BindDialog
      defaultPath={workspace.cwd}
      profiles={workspace.profiles}
      onclose={() => (bindOpen = null)}
      onsaved={(next) => {
        bindOpen = null;
        onsaved(next);
      }}
    />
  {/key}
{/if}
