<script lang="ts">
  import { onMount, tick } from 'svelte';
  import Modal from '../ui/Modal.svelte';
  import Icon from '../ui/Icon.svelte';
  import { toast } from '../toast.svelte';
  import CopyButton from '../ui/CopyButton.svelte';
  import ConfirmDialog from '../ui/ConfirmDialog.svelte';
  import ToolConfigForm from './ToolConfigForm.svelte';
  import { launchLine, resolveBinding, resolveProfile } from '../binding';
  import { productIds, productLabel } from '../bridge';
  import { locale, t, tp } from '../i18n.svelte';
  import { bindDirectory, applyProfile, launchProduct, listSnapshots, rollbackProject } from '../actions';
  import type { AppState, ApplyResult, Edition, RollbackResult, SnapshotInfo } from '../types';

  let {
    state: workspace,
    focusProduct = '',
    focusEdition = '',
    onsaved,
  }: {
    state: AppState;
    focusProduct?: string;
    focusEdition?: Edition | '';
    onsaved: (next: AppState) => void;
  } = $props();

  let adapters = $derived(workspace.adapters);
  let productList = $derived(productIds(adapters));
  let currentId = $derived(productList.includes(focusProduct) ? focusProduct : (productList[0] ?? ''));
  let editions = $derived(adapters.filter((adapter) => adapter.product === currentId));
  let effectiveEdition = $derived<Edition>(
    focusEdition && editions.some((adapter) => adapter.edition === focusEdition)
      ? focusEdition
      : (editions[0]?.edition ?? 'cli'),
  );
  let active = $derived(editions.find((adapter) => adapter.edition === effectiveEdition) ?? null);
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
  let confirmUndo = $state(false);

  let dirty = $state(false);
  let saving = $state(false);
  let creating = $state(false);
  let reset = $state(0);
  let confirmDiscard = $state(false);
  let pendingProfile = $state('');
  let binding = $state(false);
  let report = $state<HTMLDivElement>();
  let saveAs = $state(false);
  let dialog = $state<'bindings' | 'paths' | 'history' | null>(null);
  let snapshotsFailed = $state(false);
  let source = $derived(resolveBinding(workspace, workspace.cwd));
  let directories = $derived(workspace.bindings.filter((item) => item.profile === boundProfile?.name));
  let editing = $derived(dirty || saveAs || creating || !boundProfile);
  let locked = $derived(busyAnywhere || saving || binding);

  onMount(refreshSnapshots);

  $effect(() => {
    if (sheetKey) dialog = null;
  });

  function chooseProfile(select: HTMLSelectElement) {
    const choice = select.value;
    select.value = boundProfile?.name ?? '';
    if (!choice) {
      creating = true;
      reset++;
      void tick().then(() => document.getElementById('profile-name-input')?.focus());
    } else pendingProfile = choice;
  }

  function cancelSaveAs() {
    saveAs = false;
  }

  function resetDraft() {
    saveAs = false;
    creating = false;
    dirty = false;
    confirmDiscard = false;
    reset++;
  }

  function profileSaved(next: AppState) {
    outcome = null;
    rollback = null;
    resetDraft();
    onsaved(next);
  }

  async function switchProfile() {
    binding = true;
    try {
      profileSaved(await bindDirectory(workspace.cwd, pendingProfile));
      toast(t('config.switched', { name: pendingProfile }));
    } catch (cause) {
      toast(message(cause), 'error');
    } finally {
      pendingProfile = '';
      binding = false;
    }
  }

  async function revealFeedback() {
    await tick();
    report?.scrollIntoView({ block: 'nearest' });
  }

  async function refreshSnapshots() {
    try {
      snapshots = await listSnapshots();
      snapshotsFailed = false;
    } catch {
      snapshots = [];
      snapshotsFailed = true;
    }
  }

  function message(cause: unknown): string {
    return cause instanceof Error ? cause.message : String(cause);
  }

  async function applyNow() {
    if (locked || editing) return;
    const key = sheetKey;
    operation = { key, kind: 'apply' };
    outcome = null;
    rollback = null;
    try {
      outcome = { key, result: await applyProfile(currentId, effectiveEdition) };
    } catch (cause) {
      outcome = { key, error: message(cause) };
    } finally {
      // A partially failed write can still leave a restorable snapshot.
      await refreshSnapshots();
      operation = null;
      void revealFeedback();
    }
  }

  async function launchNow() {
    if (locked || editing) return;
    const key = sheetKey;
    operation = { key, kind: 'launch' };
    outcome = null;
    rollback = null;
    try {
      outcome = { key, result: await launchProduct(currentId, effectiveEdition), launched: true };
    } catch (cause) {
      outcome = { key, error: message(cause) };
    } finally {
      await refreshSnapshots();
      operation = null;
      void revealFeedback();
    }
  }

  async function undoNow() {
    if (locked || dirty || creating || saveAs) return;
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
      void revealFeedback();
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

{#snippet destination(field: 'projectSettings' | 'projectMcp' | 'projectSkills', enabled: boolean)}
  {const path = $derived(active?.[field])}
  <span class="inline-path">
    {#if !enabled}
      {t('target.empty')}
    {:else if path}
      <span class="mono truncate" title={fullProjectPath(path)}>{projectPath(path)}</span>
      <CopyButton value={fullProjectPath(path)} label={t(`copy.${field}`)} />
    {:else}
      <span class="text-warn">{t('target.unsupported')}</span>
    {/if}
  </span>
{/snippet}

{#if active}
  <div class="studio">
    <div class="workspace-content">
      <div class="context-row">
        <Icon name="folder" size={20} />
        <div class="group-title">
          <h2 class="config-heading">{t('config.title')}</h2>
          <div class="inline-path">
            <span class="mono truncate" title={workspace.cwd}>{workspace.cwd}</span>
            <CopyButton value={workspace.cwd} label={t('settings.copyWorkspace')} />
          </div>
        </div>
        <div class="profile-context">
          {#if boundProfile && !creating}
            <button type="button" class="quiet-button" aria-haspopup="dialog" onclick={() => (dialog = 'bindings')}>
              <Icon name="fork" size={14} /> {tp('config.dirs', directories.length)}
            </button>
          {/if}
          {#if creating || !workspace.profiles.length}
            <span class="pill">{t('config.new')}</span>
          {:else}
            <label class="profile-picker" title={dirty ? t('config.unsaved') : t('config.select')}>
              <span class="truncate">{boundProfile?.name ?? t('config.select')}</span>
              <span class="ml-auto rotate-90 text-ink-3"><Icon name="chevron" size={14} /></span>
              <select
                aria-label={t('config.select')}
                value={boundProfile?.name ?? ''}
                disabled={locked || dirty || saveAs}
                onchange={(event) => chooseProfile(event.currentTarget)}
              >
                {#if !boundProfile}<option value="" disabled>{t('config.select')}</option>{/if}
                {#each workspace.profiles as profile (profile.name)}
                  <option value={profile.name}>{profile.name}</option>
                {/each}
                {#if boundProfile}<option value="">+ {t('config.new')}</option>{/if}
              </select>
            </label>
          {/if}
        </div>
      </div>

      {#if !editing && (shownOutcome || shownRollback)}
        <div class="report" role="group" aria-label={t('target.report')} bind:this={report}>
          <button class="icon-btn" aria-label={t('common.close')} onclick={() => { outcome = null; rollback = null; }}>
            <Icon name="x" size={14} />
          </button>
          {#if shownOutcome?.error}
            <div class="form-error mt-3" role="alert">{shownOutcome.error}</div>
          {/if}
          {#if shownOutcome?.result}
            <div class="mono grid gap-1 rounded-md border border-line bg-surface py-3 pl-3 pr-9 text-xs" role="status">
              {#if shownOutcome.launched && active.launch}
                <div class="mono text-ok">{t('products.launched', { command: launchLine(active.launch) })}</div>
              {/if}
              {#if shownOutcome.result.files.length}
                {#each shownOutcome.result.files as file}
                  <div class="mono text-ok">{t('products.wrote', { file })}</div>
                {/each}
              {:else}
                <div class="muted">{t('products.nothingToWrite')}</div>
              {/if}
              {#each shownOutcome.result.warnings as warning}
                <div class="mono text-warn">{t('products.warning', { message: warning })}</div>
              {/each}
            </div>
          {/if}

          {#if shownRollback?.error}
            <div class="form-error mt-3" role="alert">{shownRollback.error}</div>
          {/if}
          {#if shownRollback?.result}
            <div class="mono grid gap-1 rounded-md border border-line bg-surface py-3 pl-3 pr-9 text-xs" role="status">
              <div class="mono text-ok">
                {t('products.rolledBack', { id: shownRollback.result.snapshotId, profile: shownRollback.result.profile })}
              </div>
              {#each shownRollback.result.restored as file}
                <div class="mono text-ink-2">{t('products.restored', { file })}</div>
              {/each}
              {#each shownRollback.result.removed as file}
                <div class="mono text-ink-2">{t('products.removed', { file })}</div>
              {/each}
            </div>
          {/if}
        </div>
        {#if lastSnapshot}
          <p class="mb-2 text-xs text-ink-2">
            {tp('products.snapshots', snapshots.length)} <span class="mono">{workspace.cwd}</span>{t('products.last')}
            {lastSnapshot.profile} · {productLabel(lastSnapshot.product)}
            ({t(lastSnapshot.edition === 'app' ? 'edition.app' : 'edition.cli')})
          </p>
        {/if}
      {/if}

      {#key reset}
        <ToolConfigForm
          state={workspace}
          profile={creating ? null : boundProfile}
          disabled={busyAnywhere || binding}
          {saveAs}
          onsaved={profileSaved}
          {destination}
          onstatus={(changed, busy) => { dirty = changed; saving = busy; }}
        />
      {/key}

      <div class="reference-row">
        <button type="button" class="quiet-button" aria-haspopup="dialog" onclick={() => (dialog = 'paths')}>
          <Icon name="folder" /> {t('products.nativePaths')} <Icon name="chevron" size={13} />
        </button>
        <button type="button" class="quiet-button" title={t('target.backup')} onclick={() => (dialog = 'history')} aria-haspopup="dialog">
          <Icon name="history" size={16} />
          {snapshotsFailed ? t('target.failed') : lastSnapshot ? t('target.history') + ' · ' + snapshots.length : t('target.history')}
          <span class="ml-auto"><Icon name="chevron" size={14} /></span>
        </button>
        {#if lastSnapshot}
          <button type="button" class="quiet-button text-accent" onclick={() => (confirmUndo = true)}
            disabled={locked || dirty || creating || saveAs} aria-busy={rolling}>
            <Icon name="history" size={15} /> {rolling ? t('products.restoring') : t('products.undo')}
          </button>
        {/if}
      </div>
    </div>

    <footer class="action-pane">
      <div class="footer-content">
        <div class="min-w-0">
          <div class="save-status">
            <span role="status" class="flex min-w-0 items-center gap-1.5">
              {#if editing}
                <span class="size-2 shrink-0 rounded-full bg-warn"></span>
                {saving ? t('config.saving') : saveAs || creating || !boundProfile ? t('config.new') : t('config.unsaved')}
              {:else}
                <span class="text-ok"><Icon name="check-circle" /></span>
                <span class="truncate">{t('config.savedState')} · {boundProfile?.name}</span>
              {/if}
            </span>
            {#if boundProfile && !creating && !saveAs}
              <button class="quiet-button" disabled={locked} onclick={() => (saveAs = true)}>
                <Icon name="copy" size={14} /> {t('config.saveAs')}
              </button>
            {/if}
          </div>
          {#if dirty && boundProfile && !creating && !saveAs}
            <p class="text-xs text-ink-2">{t('config.sharedHint', { name: boundProfile.name })}</p>
          {:else if !editing && !active.launch}
            <p class="text-xs text-ink-2">{t('products.launchTitleManual')}</p>
          {/if}
        </div>
        <div class="action-buttons">
          {#if editing}
            {#if saveAs}
              <button class="btn ghost" disabled={locked} onclick={cancelSaveAs}>{t('common.cancel')}</button>
            {:else if dirty || creating}
              <button class="btn ghost" disabled={locked} onclick={() => dirty ? (confirmDiscard = true) : resetDraft()}>
                {dirty ? t('config.discard') : t('common.cancel')}
              </button>
            {/if}
            <button type="submit" form="tool-config" class="btn primary" disabled={locked} aria-keyshortcuts="Control+s Meta+s" title={t('config.save') + ' (Ctrl / ⌘ + S)'}>
              <Icon name="check" /> {saving ? t('config.saving') : t('config.save')}
            </button>
          {:else}
            <button
              type="button"
              class="btn ghost"
              onclick={launchNow}
              disabled={!active.launch || locked}
              aria-busy={launching}
              title={active.launch
                ? t('products.launchTitle', { command: launchLine(active.launch) })
                : t('products.launchTitleManual')}
            >
              <Icon name="play" size={14} /> {launching ? t('products.launching') : t(active.launch ? 'products.applyLaunch' : 'products.launch')}
            </button>
            <button type="button" class="btn primary" onclick={applyNow} disabled={locked} aria-busy={applying}>
              {applying ? t('products.applying') : t('products.apply')}
            </button>
          {/if}
        </div>
      </div>
    </footer>
  </div>
{/if}

{#if dialog === 'paths' && active}
  <Modal title={t('products.nativePaths')} subtitle={productLabel(currentId) + ' · ' + t(active.edition === 'cli' ? 'edition.cli' : 'edition.app')} onclose={() => (dialog = null)}>
    <dl class="m-0 mt-2 divide-y divide-line border-y border-line">
      <div class="grid grid-cols-[140px_minmax(0,1fr)] items-center gap-4 py-2.5 max-[560px]:grid-cols-1 max-[560px]:items-start max-[560px]:gap-1">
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
      <div class="grid grid-cols-[140px_minmax(0,1fr)] items-center gap-4 py-2.5 max-[560px]:grid-cols-1 max-[560px]:items-start max-[560px]:gap-1">
        <dt class="text-sm text-ink-2">{t('products.userConfig')}</dt>
        <dd class="m-0 min-w-0 text-sm">
          <span class="flex min-w-0 items-center gap-1.5">
            <span class="mono min-w-0 truncate" title={homePath(active.userConfig)}>{homePath(active.userConfig)}</span>
            <CopyButton value={homePath(active.userConfig)} label={t('copy.userConfig')} />
          </span>
        </dd>
      </div>
      <div class="grid grid-cols-[140px_minmax(0,1fr)] items-center gap-4 py-2.5 max-[560px]:grid-cols-1 max-[560px]:items-start max-[560px]:gap-1">
        <dt class="text-sm text-ink-2">{t('products.projectMcp')}</dt>
        <dd class="m-0 min-w-0 text-sm">
          {#if active.projectMcp}
            <span class="flex min-w-0 items-center gap-1.5">
              <span class="mono min-w-0 break-all" title={fullProjectPath(active.projectMcp)}>{projectPath(active.projectMcp)}</span>
              <CopyButton value={fullProjectPath(active.projectMcp)} label={t('copy.projectMcp')} />
            </span>
          {:else}
            <span class="text-ink-3">{t('products.notWritten')}</span>
          {/if}
        </dd>
      </div>
      <div class="grid grid-cols-[140px_minmax(0,1fr)] items-center gap-4 py-2.5 max-[560px]:grid-cols-1 max-[560px]:items-start max-[560px]:gap-1">
        <dt class="text-sm text-ink-2">{t('products.projectSettings')}</dt>
        <dd class="m-0 min-w-0 text-sm">
          {#if active.projectSettings}
            <span class="flex min-w-0 items-center gap-1.5">
              <span class="mono min-w-0 break-all" title={fullProjectPath(active.projectSettings)}>{projectPath(active.projectSettings)}</span>
              <CopyButton value={fullProjectPath(active.projectSettings)} label={t('copy.projectSettings')} />
            </span>
          {:else}
            <span class="text-ink-3">{t('products.notWritten')}</span>
          {/if}
        </dd>
      </div>
      <div class="grid grid-cols-[140px_minmax(0,1fr)] items-center gap-4 py-2.5 max-[560px]:grid-cols-1 max-[560px]:items-start max-[560px]:gap-1">
        <dt class="text-sm text-ink-2">{t('products.projectSkills')}</dt>
        <dd class="m-0 min-w-0 text-sm">
          {#if active.projectSkills}
            <span class="flex min-w-0 items-center gap-1.5">
              <span class="mono min-w-0 break-all" title={fullProjectPath(active.projectSkills)}>{projectPath(active.projectSkills)}</span>
              <CopyButton value={fullProjectPath(active.projectSkills)} label={t('copy.projectSkills')} />
            </span>
          {:else}
            <span class="text-ink-3">{t('products.notWritten')}</span>
          {/if}
        </dd>
      </div>
    </dl>
    <p class="mt-2 text-xs text-ink-3">
      {t('products.projectNotePrefix')} <span class="mono">{workspace.cwd}</span>{t('products.projectNoteSuffix')}
    </p>
    <p class="mt-3 text-xs leading-[1.55] text-ink-2">
      <span class="eyebrow">{t('products.verifiedAgainst')}</span>
      <span class="ml-1.5">{active.source}</span>
    </p>
  </Modal>
{:else if dialog === 'bindings' && boundProfile}
  <Modal
    title={t('config.scope', { name: boundProfile.name })}
    subtitle={t('config.scopeHint')}
    focusOnClose={() => saveAs ? document.getElementById('profile-name-input') : null}
    onclose={() => (dialog = null)}
  >
    <ul class="divide-y divide-line">
      {#each directories as directory}
        <li class="flex items-center gap-2 py-3">
          <Icon name="folder" />
          <span class="mono min-w-0 flex-1 text-sm break-all">{directory.path}</span>
          {#if source?.path === directory.path}<span class="pill accent">{t('config.bound')}</span>{/if}
          <CopyButton value={directory.path} label={t('common.copy') + ' · ' + directory.path} />
        </li>
      {/each}
    </ul>
    {#if source && source.path !== workspace.cwd}
      <p class="hint break-all">{t('target.inherited', { path: source.path })}</p>
    {/if}
    {#snippet footer()}
      <button class="btn ghost ml-auto" data-autofocus onclick={() => (dialog = null)}>{t('common.done')}</button>
      {#if !saveAs}
        <button class="btn primary" disabled={locked} onclick={() => { dialog = null; saveAs = true; }}>
          {t('config.copyAction')}
        </button>
      {/if}
    {/snippet}
  </Modal>
{:else if dialog === 'history'}
  <Modal title={t('target.history')} subtitle={workspace.cwd} onclose={() => (dialog = null)}>
    {#if snapshotsFailed}
      <button class="btn ghost" onclick={refreshSnapshots}>{t('app.retry')}</button>
    {:else if !snapshots.length}
      <p class="text-ink-2">{t('target.none')}</p>
    {:else}
      {#each [...snapshots].reverse() as snapshot, index}
        <details class="snapshot" open={index === 0}>
          <summary class="cursor-pointer py-3">
            {productLabel(snapshot.product)} · {t(snapshot.edition === 'app' ? 'edition.app' : 'edition.cli')} · {snapshot.profile}
            {#if !index}<span class="pill accent">{t('target.latest')}</span>{/if}
            <p class="text-xs text-ink-2">{formatTime(snapshot.createdAtMs)}</p>
          </summary>
          {#each snapshot.files as file}
            <p class="mono pb-2 text-xs break-all">{file}</p>
          {/each}
        </details>
      {/each}
    {/if}
    {#snippet footer()}
      <button class="btn ghost ml-auto" data-autofocus onclick={() => (dialog = null)}>{t('common.done')}</button>
      {#if lastSnapshot}
        <button class="btn danger" disabled={locked || dirty || creating || saveAs} onclick={() => { dialog = null; confirmUndo = true; }}>
          {t('products.undo')}
        </button>
      {/if}
    {/snippet}
  </Modal>
{/if}

{#if pendingProfile}
  <ConfirmDialog
    title={t('config.switchTitle', { name: pendingProfile })}
    message={t('config.switchHint', { dir: workspace.cwd })}
    confirmLabel={t('config.switch')}
    busy={binding}
    onconfirm={switchProfile}
    onclose={() => (pendingProfile = '')}
  />
{/if}

{#if confirmDiscard}
  <ConfirmDialog
    title={t('config.discardTitle')}
    message={t('config.discardHint')}
    confirmLabel={t('config.discard')}
    danger
    onconfirm={resetDraft}
    onclose={() => (confirmDiscard = false)}
  />
{/if}

{#if confirmUndo && lastSnapshot}
  <ConfirmDialog
    title={t('products.undoConfirmTitle')}
    message={t('products.undoConfirmMessage', {
      id: lastSnapshot.id,
      profile: lastSnapshot.profile,
      product: productLabel(lastSnapshot.product),
      edition: t(lastSnapshot.edition === 'app' ? 'edition.app' : 'edition.cli'),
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
