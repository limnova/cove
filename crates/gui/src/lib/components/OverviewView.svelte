<script lang="ts">
  import { onMount } from 'svelte';
  import Icon from '../ui/Icon.svelte';
  import ConfirmDialog from '../ui/ConfirmDialog.svelte';
  import { hostOf, resolveBinding, resolveProfile } from '../binding';
  import { productBlurb, productIds, productLabel } from '../bridge';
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

  onMount(async () => {
    try {
      issues = await runDoctor();
    } catch (cause) {
      issues = [{ severity: 'error', message: cause instanceof Error ? cause.message : String(cause) }];
    }
  });

  async function unbind(path: string) {
    bindError = null;
    unbinding = true;
    try {
      onsaved(await unbindDirectory(path));
      toast(`Unbound ${path}`);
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
    <div class="eyebrow">WORKSPACE</div>
    <h1>Overview</h1>
    <p class="lede">Each directory carries its own profile into every agent.</p>
  </div>
  <div class="mono inline-flex max-w-[340px] items-center gap-2 whitespace-nowrap rounded-full border border-line bg-surface px-3 py-1.5 text-xs text-ink-2" title={workspace.cwd}>
    <Icon name="folder" size={14} />
    <span class="truncate">{workspace.cwd}</span>
  </div>
</div>

{#if current}
  <section class="card stagger px-6 pt-[22px] pb-5" style="--i: 0">
    <div class="flex items-start justify-between gap-4">
      <div>
        <div class="eyebrow">CURRENT PROFILE</div>
        <div class="mt-1 text-display leading-[1.1] font-semibold tracking-[-0.03em]">{current.name}</div>
      </div>
      <span class="pill accent"><span class="size-1.5 rounded-full bg-current"></span> bound</span>
    </div>
    <div class="mt-[22px] grid grid-cols-[1.4fr_1fr_1fr_1.2fr] gap-4 border-t border-line pt-4.5 max-[980px]:grid-cols-2">
      <div class="flex min-w-0 flex-col gap-1">
        <span class="eyebrow">PROVIDER</span>
        <span class="mono truncate text-md font-medium">{current.provider ? hostOf(current.provider.baseUrl) : 'default'}</span>
      </div>
      <div class="flex min-w-0 flex-col gap-1">
        <span class="eyebrow">MCP SERVERS</span>
        <span class="truncate text-md font-medium">{current.mcp.length}</span>
      </div>
      <div class="flex min-w-0 flex-col gap-1">
        <span class="eyebrow">SKILLS</span>
        <span class="truncate text-md font-medium">{current.skills.length}</span>
      </div>
      <div class="flex min-w-0 flex-col gap-1">
        <span class="eyebrow">MODEL</span>
        <span class="mono truncate text-md font-medium">{current.provider?.model ?? '—'}</span>
      </div>
    </div>
  </section>
{:else}
  <section class="card stagger flex flex-col items-start gap-2 p-6" style="--i: 0">
    <div class="eyebrow">CURRENT PROFILE</div>
    <p class="mt-0.5 text-lg font-semibold tracking-[-0.01em]">No profile is bound to this directory.</p>
    <p class="muted">
      {#if workspace.profiles.length}
        Choose a profile for this directory, or run <span class="mono">cove bind . &lt;profile&gt;</span>.
      {:else}
        Create a profile first, then bind this directory to it.
      {/if}
    </p>
    <div class="mt-2.5">
      {#if workspace.profiles.length}
        <button class="btn primary" onclick={() => (bindOpen = { key: ++bindSeq })}>
          <Icon name="plus" size={13} /> Bind directory
        </button>
      {:else}
        <button class="btn primary" onclick={onOpenProfiles}>
          Create a profile <Icon name="arrow" size={14} />
        </button>
      {/if}
    </div>
  </section>
{/if}

<section class="section">
  <div class="section-head">
    <h2>Products</h2>
    <button class="link-btn" onclick={onOpenProducts}>
      Native configs <Icon name="arrow" size={14} />
    </button>
  </div>
  <div class="grid grid-cols-5 gap-3 max-[980px]:grid-cols-3">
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
            <span class="rounded-sm bg-surface-2 px-1.5 py-px font-mono text-[10px] tracking-[0.06em] text-ink-2 uppercase">{adapter.edition}</span>
          {/each}
        </div>
      </button>
    {/each}
  </div>
</section>

<section class="section">
  <div class="section-head">
    <h2>Bindings</h2>
    <div class="flex items-center gap-2.5">
      <span class="eyebrow">{workspace.bindings.length} DIRECTORIES</span>
      <button class="btn ghost sm" onclick={() => (bindOpen = { key: ++bindSeq })}>
        <Icon name="plus" size={12} /> Bind directory
      </button>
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
          <span class="pill accent flex-none"><span class="size-1.5 rounded-full bg-current"></span> this directory</span>
        {/if}
        <span class="pill">{binding.profile}</span>
        <button
          class="icon-btn danger -mr-0.5"
          aria-label={`Unbind ${binding.path}`}
          title="Unbind directory"
          onclick={() => (confirmUnbind = binding)}
        >
          <Icon name="x" size={13} />
        </button>
      </div>
    {:else}
      <div class="muted px-4 py-4.5 text-sm">No directories bound yet.</div>
    {/each}
  </div>
</section>

<section class="section">
  <div class="section-head">
    <h2>Health</h2>
    <span class="eyebrow">
      {issues === null ? 'CHECKING' : `${issues.length} ${issues.length === 1 ? 'ISSUE' : 'ISSUES'}`}
    </span>
  </div>
  <div class="card divide-y divide-line overflow-hidden">
    {#if issues === null}
      <div class="px-4 py-3 text-sm text-ink-2">Checking config and local tools…</div>
    {:else if issues.length === 0}
      <div class="flex items-center gap-2.5 px-4 py-3 text-sm text-ok"><Icon name="check" size={14} /> No issues detected.</div>
    {:else}
      {#each issues as issue, i (i)}
        <div class="flex items-center gap-2.5 px-4 py-3 text-sm text-ink">
          <span class="size-[7px] flex-none rounded-full {issue.severity === 'error' ? 'bg-danger' : 'bg-warn'}"></span>
          <span class="min-w-0 flex-1">{issue.message}</span>
          <span class="mono text-2xs tracking-[0.08em] text-ink-3 uppercase">{issue.severity}</span>
        </div>
      {/each}
    {/if}
  </div>
</section>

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

{#if confirmUnbind}
  <ConfirmDialog
    title="Unbind directory?"
    message={`${confirmUnbind.path} will no longer resolve profile “${confirmUnbind.profile}”.`}
    detail="Files already written by previous applies are not changed. You can bind the directory again at any time."
    confirmLabel="Unbind"
    busyLabel="Unbinding…"
    danger
    busy={unbinding}
    onconfirm={confirmUnbindNow}
    onclose={() => {
      if (!unbinding) confirmUnbind = null;
    }}
  />
{/if}
