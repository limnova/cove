<script lang="ts">
  import { onMount } from 'svelte';
  import Icon from '../ui/Icon.svelte';
  import ConfirmDialog from '../ui/ConfirmDialog.svelte';
  import { hostOf, resolveBinding, resolveProfile } from '../binding';
  import { productIds, productLabel } from '../bridge';
  import { productBlurb, t, tp } from '../i18n.svelte';
  import { runDoctor, unbindDirectory } from '../actions';
  import { toast } from '../toast.svelte';
  import BindDialog from './BindDialog.svelte';
  import type { AppState, Binding, DoctorIssue } from '../types';

  let {
    state: workspace,
    onOpenProfiles,
    onOpenProducts,
    onOpenProduct,
    onsaved,
  }: {
    state: AppState;
    onOpenProfiles: () => void;
    onOpenProducts: () => void;
    onOpenProduct: (product: string) => void;
    onsaved: (next: AppState) => void;
  } = $props();

  let current = $derived(resolveProfile(workspace, workspace.cwd));
  let currentBinding = $derived(resolveBinding(workspace, workspace.cwd));
  let productList = $derived(productIds(workspace.adapters));
  let bindSeq = 0;
  let bindOpen = $state<{ key: number } | null>(null);
  let bindError = $state<string | null>(null);
  let issues = $state<DoctorIssue[] | null>(null);
  let confirmUnbind = $state<Binding | null>(null);
  let unbinding = $state(false);

  async function refreshHealth() {
    issues = null;
    try {
      issues = await runDoctor();
    } catch (cause) {
      issues = [{ severity: 'error', message: cause instanceof Error ? cause.message : String(cause) }];
    }
  }

  onMount(() => {
    void refreshHealth();
  });

  async function unbind(path: string) {
    bindError = null;
    unbinding = true;
    try {
      onsaved(await unbindDirectory(path));
      toast(t('overview.unbound', { path }));
      void refreshHealth();
    } catch (cause) {
      bindError = cause instanceof Error ? cause.message : String(cause);
    } finally {
      unbinding = false;
      confirmUnbind = null;
    }
  }

  function confirmUnbindNow() {
    const target = confirmUnbind;
    if (target) void unbind(target.path);
  }

  function editionsFor(id: string) {
    return workspace.adapters.filter((adapter) => adapter.product === id);
  }

  function isCurrentBinding(binding: Binding): boolean {
    return currentBinding?.path === binding.path && currentBinding?.profile === binding.profile;
  }
</script>

<div class="view-head">
  <div>
    <div class="eyebrow">{t('overview.eyebrow')}</div>
    <h1>{t('overview.title')}</h1>
    <p class="lede">{t('overview.lede')}</p>
  </div>
  <div class="mono inline-flex max-w-[340px] items-center gap-2 whitespace-nowrap rounded-full border border-line bg-surface px-3 py-1.5 text-xs text-ink-2 max-[640px]:max-w-full" title={workspace.cwd}>
    <Icon name="folder" size={14} />
    <span class="min-w-0 truncate">{workspace.cwd}</span>
  </div>
</div>

{#if current}
  <section class="card stagger px-6 pt-[22px] pb-5" style="--i: 0">
    <div class="flex items-start justify-between gap-4">
      <div>
        <div class="eyebrow">{t('overview.currentProfile')}</div>
        <div class="mt-1 text-display leading-[1.1] font-semibold tracking-[-0.03em]">{current.name}</div>
      </div>
      <span class="pill accent"><span class="size-1.5 rounded-full bg-current"></span> {t('overview.bound')}</span>
    </div>
    <div class="mt-[22px] grid grid-cols-[1.4fr_1fr_1fr_1.2fr] gap-4 border-t border-line pt-4.5 max-[980px]:grid-cols-2">
      <div class="flex min-w-0 flex-col gap-1">
        <span class="eyebrow">{t('overview.provider')}</span>
        <span class="mono truncate text-md font-medium">{current.provider ? hostOf(current.provider.baseUrl) : t('overview.defaultProvider')}</span>
      </div>
      <div class="flex min-w-0 flex-col gap-1">
        <span class="eyebrow">{t('overview.mcpServers')}</span>
        <span class="truncate text-md font-medium">{current.mcp.length}</span>
      </div>
      <div class="flex min-w-0 flex-col gap-1">
        <span class="eyebrow">{t('overview.skills')}</span>
        <span class="truncate text-md font-medium">{current.skills.length}</span>
      </div>
      <div class="flex min-w-0 flex-col gap-1">
        <span class="eyebrow">{t('overview.model')}</span>
        <span class="mono truncate text-md font-medium">{current.provider?.model ?? '—'}</span>
      </div>
    </div>
  </section>
{:else}
  <section class="card stagger flex flex-col items-start gap-2 p-6" style="--i: 0">
    <div class="eyebrow">{t('overview.currentProfile')}</div>
    <p class="mt-0.5 text-lg font-semibold tracking-[-0.01em]">{t('overview.noProfileTitle')}</p>
    <p class="muted">
      {#if workspace.profiles.length}
        {t('overview.noProfileHintPrefix')} <span class="mono">cove bind . &lt;profile&gt;</span>{t('overview.noProfileHintSuffix')}
      {:else}
        {t('overview.noProfileHintEmpty')}
      {/if}
    </p>
    <div class="mt-2.5">
      {#if workspace.profiles.length}
        <button class="btn primary" onclick={() => (bindOpen = { key: ++bindSeq })}>
          <Icon name="plus" size={13} /> {t('overview.bindDirectory')}
        </button>
      {:else}
        <button class="btn primary" onclick={onOpenProfiles}>
          {t('overview.createProfile')} <Icon name="arrow" size={14} />
        </button>
      {/if}
    </div>
  </section>
{/if}

<section class="section">
  <div class="section-head">
    <h2>{t('overview.products')}</h2>
    <button class="link-btn" onclick={onOpenProducts}>
      {t('overview.nativeConfigs')} <Icon name="arrow" size={14} />
    </button>
  </div>
  <div class="grid grid-cols-5 gap-3 max-[980px]:grid-cols-3 max-[520px]:grid-cols-2">
    {#each productList as id, i (id)}
      <button
        class="stagger flex flex-col items-start gap-1 rounded-md border border-line bg-surface px-3.5 pt-3.5 pb-3 text-left transition-[transform,box-shadow,border-color] duration-180 ease-soft hover:-translate-y-0.5 hover:border-line-2 hover:shadow-pop active:-translate-y-px active:scale-[0.985] active:duration-90"
        style="--i: {i + 1}"
        onclick={() => onOpenProduct(id)}
      >
        <div class="text-base font-semibold tracking-[-0.01em]">{productLabel(id)}</div>
        <div class="min-h-[2.8em] text-xs leading-[1.4] text-ink-2">{productBlurb(id)}</div>
        <div class="mt-2 flex gap-1">
          {#each editionsFor(id) as adapter (adapter.edition)}
            <span class="rounded-sm bg-surface-2 px-1.5 py-px font-mono text-2xs tracking-[0.06em] text-ink-2 uppercase">{adapter.edition}</span>
          {/each}
        </div>
      </button>
    {/each}
  </div>
</section>

<div class="min-[1360px]:grid min-[1360px]:grid-cols-[minmax(0,1.55fr)_minmax(0,1fr)] min-[1360px]:items-start min-[1360px]:gap-6">
  <section class="section">
    <div class="section-head">
      <h2>{t('overview.bindings')}</h2>
      <div class="flex items-center gap-2.5">
        <span class="eyebrow">{tp('overview.directories', workspace.bindings.length)}</span>
        {#if workspace.profiles.length}
          <button class="btn ghost sm" onclick={() => (bindOpen = { key: ++bindSeq })}>
            <Icon name="plus" size={12} /> {t('overview.bindDirectory')}
          </button>
        {/if}
      </div>
    </div>
    {#if bindError}
      <div class="form-error mb-2.5" role="alert">{bindError}</div>
    {/if}
    <div class="card stagger divide-y divide-line overflow-hidden" style="--i: 3">
      {#each workspace.bindings as binding (binding.path)}
        <div class="flex items-center gap-2.5 py-2.5 pr-3 pl-4 text-ink-2 transition-colors duration-120 ease-soft hover:bg-surface-2">
          <Icon name="folder" size={15} />
          <span class="mono min-w-0 flex-1 truncate text-sm text-ink" title={binding.path}>{binding.path}</span>
          {#if isCurrentBinding(binding)}
            <span class="pill accent flex-none"><span class="size-1.5 rounded-full bg-current"></span> {t('overview.thisDirectory')}</span>
          {/if}
          <span class="pill">{binding.profile}</span>
          <button
            class="icon-btn danger -mr-0.5"
            aria-label={t('overview.unbindAria', { path: binding.path })}
            title={t('overview.unbindTitle')}
            onclick={() => (confirmUnbind = binding)}
          >
            <Icon name="x" size={13} />
          </button>
        </div>
      {:else}
        <div class="muted px-4 py-4.5 text-sm">{t('overview.noBindings')}</div>
      {/each}
    </div>
  </section>
  
  <section class="section">
    <div class="section-head">
      <h2>{t('overview.health')}</h2>
      <span class="eyebrow">
        {issues === null ? t('overview.checking') : tp('overview.issues', issues.length)}
      </span>
    </div>
    <div class="card divide-y divide-line overflow-hidden" aria-busy={issues === null ? 'true' : undefined}>
      {#if issues === null}
        <div class="px-4 py-3 text-sm text-ink-2" role="status">{t('overview.healthChecking')}</div>
      {:else if issues.length === 0}
        <div class="flex items-center gap-2.5 px-4 py-3 text-sm text-ok"><Icon name="check" size={14} /> {t('overview.healthOk')}</div>
      {:else}
        {#each issues as issue, i (i)}
          <div class="flex items-center gap-2.5 px-4 py-3 text-sm text-ink">
            <span class="size-[7px] flex-none rounded-full {issue.severity === 'error' ? 'bg-danger' : 'bg-warn'}"></span>
            <span class="min-w-0 flex-1">{issue.message}</span>
            <span class="mono text-2xs tracking-[0.08em] text-ink-3 uppercase">{issue.severity === 'error' ? t('overview.severityError') : t('overview.severityWarning')}</span>
          </div>
        {/each}
      {/if}
    </div>
  </section>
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
        void refreshHealth();
      }}
    />
  {/key}
{/if}

{#if confirmUnbind}
  <ConfirmDialog
    title={t('overview.unbindConfirmTitle')}
    message={t('overview.unbindConfirmMessage', { path: confirmUnbind.path, profile: confirmUnbind.profile })}
    detail={t('overview.unbindConfirmDetail')}
    confirmLabel={t('overview.unbind')}
    busyLabel={t('overview.unbinding')}
    danger
    busy={unbinding}
    onconfirm={confirmUnbindNow}
    onclose={() => {
      if (!unbinding) confirmUnbind = null;
    }}
  />
{/if}
