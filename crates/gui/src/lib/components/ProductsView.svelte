<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { fly } from 'svelte/transition';
  import Icon from '../ui/Icon.svelte';
  import CopyButton from '../ui/CopyButton.svelte';
  import ConfirmDialog from '../ui/ConfirmDialog.svelte';
  import BindDialog from './BindDialog.svelte';
  import { launchLine, resolveProfile } from '../binding';
  import { productIds, productLabel } from '../bridge';
  import { motionMs } from '../motion';
  import { locale, productBlurb, t, tp } from '../i18n.svelte';
  import { applyProfile, launchProduct, listSnapshots, rollbackProject } from '../actions';
  import type { AppState, ApplyResult, Edition, RollbackResult, SnapshotInfo } from '../types';

  let {
    state: workspace,
    focusProduct = '',
    onsaved,
    onOpenProfiles,
  }: {
    state: AppState;
    focusProduct?: string;
    onsaved: (next: AppState) => void;
    onOpenProfiles: () => void;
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
  let editions = $derived(adapters.filter((a) => a.product === currentId));
  let effectiveEdition = $derived(
    editions.some((a) => a.edition === edition) ? edition : (editions[0]?.edition ?? 'cli'),
  );
  let active = $derived(editions.find((a) => a.edition === effectiveEdition) ?? null);
  let boundProfile = $derived(resolveProfile(workspace, workspace.cwd));
  let sheetKey = $derived(`${currentId}-${effectiveEdition}`);
  let operation = $state<{ key: string; kind: 'apply' | 'launch' | 'undo' } | null>(null);
  let applying = $derived(operation?.key === sheetKey && operation.kind === 'apply');
  let launching = $derived(operation?.key === sheetKey && operation.kind === 'launch');
  let rolling = $derived(operation?.key === sheetKey && operation.kind === 'undo');
  let busyAnywhere = $derived(operation !== null);
  let snapshots = $state<SnapshotInfo[]>([]);
  let outcome = $state<{ key: string; result?: ApplyResult; error?: string; launched?: boolean } | null>(null);
  let rollback = $state<{ key: string; result?: RollbackResult; error?: string } | null>(null);
  let shownOutcome = $derived(outcome && outcome.key === sheetKey ? outcome : null);
  let shownRollback = $derived(rollback && rollback.key === sheetKey ? rollback : null);
  let lastSnapshot = $derived(snapshots.length ? snapshots[snapshots.length - 1] : null);
  let bindSeq = 0;
  let bindOpen = $state<{ key: number } | null>(null);
  let confirmUndo = $state(false);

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
    if (operation) return;
    const key = sheetKey;
    operation = { key, kind: 'apply' };
    outcome = null;
    rollback = null;
    try {
      outcome = { key, result: await applyProfile(currentId, effectiveEdition) };
      await refreshSnapshots();
    } catch (cause) {
      outcome = { key, error: message(cause) };
    } finally {
      operation = null;
    }
  }

  async function launchNow() {
    if (operation) return;
    const key = sheetKey;
    operation = { key, kind: 'launch' };
    outcome = null;
    rollback = null;
    try {
      outcome = { key, result: await launchProduct(currentId, effectiveEdition), launched: true };
      await refreshSnapshots();
    } catch (cause) {
      outcome = { key, error: message(cause) };
    } finally {
      operation = null;
    }
  }

  async function undoNow() {
    if (operation) return;
    const key = sheetKey;
    operation = { key, kind: 'undo' };
    rollback = null;
    outcome = null;
    try {
      rollback = { key, result: await rollbackProject() };
      await refreshSnapshots();
    } catch (cause) {
      rollback = { key, error: message(cause) };
    } finally {
      operation = null;
      confirmUndo = false;
    }
  }

  function formatTime(ms: number): string {
    return new Date(ms).toLocaleString(locale.current === 'zh' ? 'zh-CN' : 'en-US');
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
    <div class="eyebrow">{t('products.eyebrow')}</div>
    <h1>{t('products.title')}</h1>
    <p class="lede">{t('products.lede')}</p>
  </div>
  <span class="pill mono">{t('products.count', { products: productList.length, editions: adapters.length })}</span>
</div>

<div class="grid grid-cols-[250px_minmax(0,1fr)] items-start gap-5 max-[980px]:grid-cols-1 min-[1440px]:grid-cols-[280px_minmax(0,1fr)] min-[1440px]:gap-6">
  <div class="card flex flex-col gap-0.5 p-1.5" role="tablist" aria-label={t('products.tablist')} aria-orientation="vertical">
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
              class="rounded-[4px] bg-surface-2 px-[5px] font-mono text-2xs tracking-[0.07em] text-ink-2 uppercase group-[.active]:bg-surface"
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
      <div class="card overflow-hidden" in:fly={{ y: 8, duration: motionMs(220) }}>
        <header class="flex flex-wrap items-center justify-between gap-x-4 gap-y-3 border-b border-line px-[22px] pt-5 pb-[18px]">
          <div>
            <div class="eyebrow">{t('products.detailEyebrow')}</div>
            <h2 class="mt-1 text-2xl tracking-[-0.03em]">{productLabel(currentId)}</h2>
          </div>

          <div class="seg w-[148px]" role="group" aria-label={t('products.editionGroup')} style="--idx: {effectiveEdition === 'cli' ? 0 : 1}; --count: 2">
            <span class="seg-thumb"></span>
            <button
              type="button"
              class={{ on: effectiveEdition === 'cli' }}
              aria-pressed={effectiveEdition === 'cli'}
              disabled={!editions.some((a) => a.edition === 'cli')}
              onclick={() => (edition = 'cli')}
            >
              CLI
            </button>
            <button
              type="button"
              class={{ on: effectiveEdition === 'app' }}
              aria-pressed={effectiveEdition === 'app'}
              disabled={!editions.some((a) => a.edition === 'app')}
              onclick={() => (edition = 'app')}
            >
              App
            </button>
          </div>
        </header>

        {#key sheetKey}
          <div class="px-[22px] pt-2 pb-5" in:fly={{ y: 6, duration: motionMs(180) }}>
            <dl class="m-0 divide-y divide-line">
              <div class="grid grid-cols-[140px_minmax(0,1fr)] items-center gap-4 py-[9px] max-[560px]:grid-cols-1 max-[560px]:items-start max-[560px]:gap-1 max-[560px]:py-2.5">
                <dt class="text-sm text-ink-2">{t('products.launch')}</dt>
                <dd class="m-0 min-w-0 text-sm">
                  {#if active.launch}
                    <span class="flex min-w-0 items-center gap-1.5">
                      <span class="mono inline-block min-w-0 truncate rounded-sm bg-surface-2 px-2 py-0.5 text-xs text-ink">{launchLine(active.launch)}</span>
                      <CopyButton value={launchLine(active.launch)} label={t('copy.command')} />
                    </span>
                  {:else}
                    <span class="text-ink-3">{t('products.openManually')}</span>
                  {/if}
                </dd>
              </div>
              <div class="grid grid-cols-[140px_minmax(0,1fr)] items-center gap-4 py-[9px] max-[560px]:grid-cols-1 max-[560px]:items-start max-[560px]:gap-1 max-[560px]:py-2.5">
                <dt class="text-sm text-ink-2">{t('products.userConfig')}</dt>
                <dd class="m-0 min-w-0 text-sm">
                  <span class="flex min-w-0 items-center gap-1.5">
                    <span class="mono min-w-0 truncate" title={homePath(active.userConfig)}>{homePath(active.userConfig)}</span>
                    <CopyButton value={homePath(active.userConfig)} label={t('copy.userConfig')} />
                  </span>
                </dd>
              </div>
              <div class="grid grid-cols-[140px_minmax(0,1fr)] items-center gap-4 py-[9px] max-[560px]:grid-cols-1 max-[560px]:items-start max-[560px]:gap-1 max-[560px]:py-2.5">
                <dt class="text-sm text-ink-2">{t('products.projectMcp')}</dt>
                <dd class="m-0 min-w-0 text-sm">
                  {#if active.projectMcp}
                    <span class="flex min-w-0 items-center gap-1.5">
                      <span class="mono min-w-0 truncate" title={fullProjectPath(active.projectMcp)}>{projectPath(active.projectMcp)}</span>
                      <CopyButton value={fullProjectPath(active.projectMcp)} label={t('copy.projectMcp')} />
                    </span>
                  {:else}
                    <span class="text-ink-3">{t('products.notWritten')}</span>
                  {/if}
                </dd>
              </div>
              <div class="grid grid-cols-[140px_minmax(0,1fr)] items-center gap-4 py-[9px] max-[560px]:grid-cols-1 max-[560px]:items-start max-[560px]:gap-1 max-[560px]:py-2.5">
                <dt class="text-sm text-ink-2">{t('products.projectSettings')}</dt>
                <dd class="m-0 min-w-0 text-sm">
                  {#if active.projectSettings}
                    <span class="flex min-w-0 items-center gap-1.5">
                      <span class="mono min-w-0 truncate" title={fullProjectPath(active.projectSettings)}>{projectPath(active.projectSettings)}</span>
                      <CopyButton value={fullProjectPath(active.projectSettings)} label={t('copy.projectSettings')} />
                    </span>
                  {:else}
                    <span class="text-ink-3">{t('products.notWritten')}</span>
                  {/if}
                </dd>
              </div>
              <div class="grid grid-cols-[140px_minmax(0,1fr)] items-center gap-4 py-[9px] max-[560px]:grid-cols-1 max-[560px]:items-start max-[560px]:gap-1 max-[560px]:py-2.5">
                <dt class="text-sm text-ink-2">{t('products.projectSkills')}</dt>
                <dd class="m-0 min-w-0 text-sm">
                  {#if active.projectSkills}
                    <span class="flex min-w-0 items-center gap-1.5">
                      <span class="mono min-w-0 truncate" title={fullProjectPath(active.projectSkills)}>{projectPath(active.projectSkills)}</span>
                      <CopyButton value={fullProjectPath(active.projectSkills)} label={t('copy.projectSkills')} />
                    </span>
                  {:else}
                    <span class="text-ink-3">{t('products.notWritten')}</span>
                  {/if}
                </dd>
              </div>
            </dl>
            <p class="mt-1.5 text-xs text-ink-3">
              {t('products.projectNotePrefix')} <span class="mono">{workspace.cwd}</span>{t('products.projectNoteSuffix')}
            </p>

            <footer class="mt-3.5 border-t border-dashed border-line pt-3.5">
              <span class="eyebrow">{t('products.verifiedAgainst')}</span>
              <p class="mt-1 text-xs leading-[1.55] text-ink-2">{active.source}</p>
            </footer>

            <div class="mt-4 flex items-center justify-between gap-4 border-t border-line pt-4 max-[640px]:flex-col max-[640px]:items-start">
              {#if boundProfile}
                <p class="text-sm leading-[1.5] text-ink-2">
                  {t('products.writePrefix')} <strong class="font-semibold text-ink">{boundProfile.name}</strong>
                  {t('products.writeMid')} <span class="mono">{workspace.cwd}</span>{t('products.writeSuffix')}
                </p>
                <div class="flex flex-none items-center gap-2">
                  <button
                    type="button"
                    class="btn ghost"
                    onclick={launchNow}
                    disabled={!active.launch || busyAnywhere}
                    aria-busy={launching ? 'true' : undefined}
                    title={active.launch
                      ? t('products.launchTitle', { command: launchLine(active.launch) })
                      : t('products.launchTitleManual')}
                  >
                    {launching ? t('products.launching') : t('products.launch')}
                  </button>
                  <button
                    type="button"
                    class="btn primary"
                    onclick={applyNow}
                    disabled={busyAnywhere}
                    aria-busy={applying ? 'true' : undefined}
                  >
                    {applying ? t('products.applying') : t('products.apply')}
                  </button>
                </div>
              {:else}
                <p class="text-sm leading-[1.5] text-ink-2">
                  {t('products.unboundPrefix')} <span class="mono">{workspace.cwd}</span>{t('products.unboundSuffix')}
                </p>
                <div class="flex flex-none items-center gap-2">
                  {#if workspace.profiles.length}
                    <button type="button" class="btn ghost" onclick={() => (bindOpen = { key: ++bindSeq })}>
                      <Icon name="plus" size={13} /> {t('products.bindDirectory')}
                    </button>
                  {:else}
                    <button type="button" class="btn primary" onclick={onOpenProfiles}>
                      {t('overview.createProfile')}
                    </button>
                  {/if}
                </div>
              {/if}
            </div>

            {#if shownOutcome?.error}
              <div class="form-error mt-3" role="alert">{shownOutcome.error}</div>
            {/if}
            {#if shownOutcome?.result}
              <div class="mt-3 flex flex-col gap-2" role="status">
                {#if shownOutcome.launched && active.launch}
                  <div class="mono text-ok">{t('products.launched', { command: launchLine(active.launch) })}</div>
                {/if}
                <div class="flex flex-col gap-1 rounded-sm bg-surface-2 px-3 py-2.5 text-xs">
                  {#if shownOutcome.result.files.length}
                    {#each shownOutcome.result.files as file (file)}
                      <div class="mono text-ok">{t('products.wrote', { file })}</div>
                    {/each}
                  {:else}
                    <div class="muted">{t('products.nothingToWrite')}</div>
                  {/if}
                  {#each shownOutcome.result.warnings as warning (warning)}
                    <div class="mono text-warn">{t('products.warning', { message: warning })}</div>
                  {/each}
                </div>
              </div>
            {/if}

            {#if lastSnapshot}
              <div class="mt-4 flex items-center justify-between gap-4 border-t border-line pt-4 max-[640px]:flex-col max-[640px]:items-start">
                <p class="text-xs leading-[1.55] text-ink-2">
                  {tp('products.snapshots', snapshots.length)} <span class="mono">{workspace.cwd}</span>{t('products.last')} {lastSnapshot.profile}
                  <span class="text-ink-3">·</span> {productLabel(lastSnapshot.product)} ({lastSnapshot.edition.toUpperCase()})
                  <span class="text-ink-3">·</span> {formatTime(lastSnapshot.createdAtMs)}
                </p>
                <button
                  type="button"
                  class="btn ghost"
                  onclick={() => (confirmUndo = true)}
                  disabled={busyAnywhere}
                  aria-busy={rolling ? 'true' : undefined}
                >
                  {rolling ? t('products.restoring') : t('products.undo')}
                </button>
              </div>
            {/if}

            {#if shownRollback?.error}
              <div class="form-error mt-3" role="alert">{shownRollback.error}</div>
            {/if}
            {#if shownRollback?.result}
              <div class="mt-3 flex flex-col gap-1 rounded-sm bg-surface-2 px-3 py-2.5 text-xs" role="status">
                <div class="mono text-ok">
                  {t('products.rolledBack', { id: shownRollback.result.snapshotId, profile: shownRollback.result.profile })}
                </div>
                {#each shownRollback.result.restored as file (file)}
                  <div class="mono text-ink-2">{t('products.restored', { file })}</div>
                {/each}
                {#each shownRollback.result.removed as file (file)}
                  <div class="mono text-ink-2">{t('products.removed', { file })}</div>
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

{#if confirmUndo && lastSnapshot}
  <ConfirmDialog
    title={t('products.undoConfirmTitle')}
    message={t('products.undoConfirmMessage', {
      id: lastSnapshot.id,
      profile: lastSnapshot.profile,
      product: productLabel(lastSnapshot.product),
      edition: lastSnapshot.edition.toUpperCase(),
    })}
    detail={t('products.undoConfirmDetail')}
    confirmLabel={t('products.undo')}
    busyLabel={t('products.restoring')}
    danger
    busy={rolling}
    onconfirm={() => void undoNow()}
    onclose={() => {
      if (!rolling) confirmUndo = false;
    }}
  />
{/if}
