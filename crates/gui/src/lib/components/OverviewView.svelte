<script lang="ts">
  import { onMount } from 'svelte';
  import Icon from '../ui/Icon.svelte';
  import { hostOf, resolveProfile } from '../binding';
  import { productBlurb, productIds, productLabel } from '../bridge';
  import { runDoctor, unbindDirectory } from '../actions';
  import BindDialog from './BindDialog.svelte';
  import type { AppState, DoctorIssue } from '../types';

  let {
    state: workspace,
    onOpenProfiles,
    onOpenProducts,
    onsaved,
  }: {
    state: AppState;
    onOpenProfiles: () => void;
    onOpenProducts: () => void;
    onsaved: (next: AppState) => void;
  } = $props();

  let current = $derived(resolveProfile(workspace, workspace.cwd));
  let productList = $derived(productIds(workspace.adapters));
  let bindSeq = 0;
  let bindOpen = $state<{ key: number } | null>(null);
  let bindError = $state<string | null>(null);
  let issues = $state<DoctorIssue[] | null>(null);

  onMount(async () => {
    try {
      issues = await runDoctor();
    } catch (cause) {
      issues = [{ severity: 'error', message: cause instanceof Error ? cause.message : String(cause) }];
    }
  });

  async function unbind(path: string) {
    bindError = null;
    try {
      onsaved(await unbindDirectory(path));
    } catch (cause) {
      bindError = cause instanceof Error ? cause.message : String(cause);
    }
  }

  function editionsFor(id: string) {
    return workspace.adapters.filter((adapter) => adapter.product === id);
  }
</script>

<div class="view-head">
  <div>
    <div class="eyebrow">WORKSPACE</div>
    <h1>Overview</h1>
    <p class="lede">Each directory carries its own profile into every agent.</p>
  </div>
  <div class="cwd mono" title={workspace.cwd}>
    <Icon name="folder" size={14} />
    <span>{workspace.cwd}</span>
  </div>
</div>

{#if current}
  <section class="hero card stagger" style="--i: 0">
    <div class="hero-top">
      <div>
        <div class="eyebrow">CURRENT PROFILE</div>
        <div class="hero-name">{current.name}</div>
      </div>
      <span class="pill accent"><span class="dot"></span> bound</span>
    </div>
    <div class="hero-grid">
      <div class="stat">
        <span class="eyebrow">PROVIDER</span>
        <span class="stat-value mono">{current.provider ? hostOf(current.provider.baseUrl) : 'default'}</span>
      </div>
      <div class="stat">
        <span class="eyebrow">MCP SERVERS</span>
        <span class="stat-value">{current.mcp.length}</span>
      </div>
      <div class="stat">
        <span class="eyebrow">SKILLS</span>
        <span class="stat-value">{current.skills.length}</span>
      </div>
      <div class="stat">
        <span class="eyebrow">MODEL</span>
        <span class="stat-value mono">{current.provider?.model ?? '—'}</span>
      </div>
    </div>
  </section>
{:else}
  <section class="hero card empty">
    <div class="eyebrow">CURRENT PROFILE</div>
    <p class="empty-title">No profile is bound to this directory.</p>
    <p class="muted">
      Bind one with <span class="mono">cove bind . &lt;profile&gt;</span>, then return here.
    </p>
    <button class="ghost" onclick={onOpenProfiles}>
      Review profiles <Icon name="arrow" size={14} />
    </button>
  </section>
{/if}

<section class="section">
  <div class="section-head">
    <h2>Products</h2>
    <button class="link-btn" onclick={onOpenProducts}>
      Native configs <Icon name="arrow" size={14} />
    </button>
  </div>
  <div class="products">
    {#each productList as id, i (id)}
      <button class="product stagger" style="--i: {i + 1}" onclick={onOpenProducts}>
        <div class="product-name">{productLabel(id)}</div>
        <div class="product-blurb">{productBlurb(id)}</div>
        <div class="product-editions">
          {#each editionsFor(id) as adapter (adapter.edition)}
            <span class="edition">{adapter.edition}</span>
          {/each}
        </div>
      </button>
    {/each}
  </div>
</section>

<section class="section">
  <div class="section-head">
    <h2>Bindings</h2>
    <div class="head-right">
      <span class="count eyebrow">{workspace.bindings.length} DIRECTORIES</span>
      <button class="btn ghost sm" onclick={() => (bindOpen = { key: ++bindSeq })}>
        <Icon name="plus" size={12} /> Bind directory
      </button>
    </div>
  </div>
  {#if bindError}
    <div class="form-error bind-error" role="alert">{bindError}</div>
  {/if}
  <div class="bindings card stagger" style="--i: 3">
    {#each workspace.bindings as binding (binding.path)}
      <div class="binding-row">
        <Icon name="folder" size={15} />
        <span class="mono binding-path">{binding.path}</span>
        <span class="pill">{binding.profile}</span>
        <button
          class="unbind"
          aria-label={`Unbind ${binding.path}`}
          title="Unbind"
          onclick={() => unbind(binding.path)}
        >
          <Icon name="x" size={13} />
        </button>
      </div>
    {:else}
      <div class="binding-empty muted">No directories bound yet.</div>
    {/each}
  </div>
</section>

<section class="section">
  <div class="section-head">
    <h2>Health</h2>
    <span class="count eyebrow">{issues === null ? 'CHECKING' : `${issues.length} ISSUES`}</span>
  </div>
  <div class="health card">
    {#if issues === null}
      <div class="health-row muted">Checking config and local tools…</div>
    {:else if issues.length === 0}
      <div class="health-row ok"><Icon name="check" size={14} /> No issues detected.</div>
    {:else}
      {#each issues as issue, i (i)}
        <div class="health-row">
          <span class={{ sev: true, error: issue.severity === 'error', warn: issue.severity === 'warning' }}></span>
          <span class="health-msg">{issue.message}</span>
          <span class="sev-label mono">{issue.severity}</span>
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

<style>
  .cwd {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    max-width: 340px;
    padding: 6px 12px;
    border: 1px solid var(--c-line);
    border-radius: var(--r-full);
    background: var(--c-surface);
    color: var(--c-ink-2);
    font-size: var(--text-xs);
    white-space: nowrap;
  }

  .cwd span {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .hero {
    padding: 22px 24px 20px;
  }

  .hero-top {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 16px;
  }

  .hero-name {
    margin-top: 4px;
    font-size: var(--text-display);
    font-weight: 600;
    letter-spacing: -0.03em;
    line-height: 1.1;
  }

  .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: currentColor;
  }

  .hero-grid {
    display: grid;
    grid-template-columns: 1.4fr 1fr 1fr 1.2fr;
    gap: 16px;
    margin-top: 22px;
    padding-top: 18px;
    border-top: 1px solid var(--c-line);
  }

  .stat {
    display: flex;
    flex-direction: column;
    gap: 5px;
    min-width: 0;
  }

  .stat-value {
    font-size: var(--text-md);
    font-weight: 500;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .empty {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 8px;
    padding: 24px;
  }

  .empty-title {
    font-size: var(--text-lg);
    font-weight: 600;
    letter-spacing: -0.01em;
    margin-top: 2px;
  }

  .ghost {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    margin-top: 10px;
    padding: 7px 12px;
    border: 1px solid var(--c-line);
    border-radius: var(--r-sm);
    font-size: var(--text-sm);
    font-weight: 500;
    transition:
      border-color var(--t-fast) var(--e-out),
      background-color var(--t-fast) var(--e-out),
      transform 90ms var(--e-out);
  }

  .ghost:hover {
    border-color: var(--c-line-2);
    background: var(--c-surface-2);
  }

  .ghost:active {
    transform: scale(0.97);
  }

  .products {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 12px;
  }

  .product {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 4px;
    padding: 14px 14px 12px;
    text-align: left;
    background: var(--c-surface);
    border: 1px solid var(--c-line);
    border-radius: var(--r-md);
    transition:
      transform var(--t-base) var(--e-out),
      box-shadow var(--t-base) var(--e-out),
      border-color var(--t-base) var(--e-out);
  }

  .product:hover {
    transform: translateY(-2px);
    border-color: var(--c-line-2);
    box-shadow: var(--shadow-2);
  }

  .product:active {
    transform: translateY(-1px) scale(0.985);
    transition-duration: 90ms;
  }

  .product-name {
    font-size: var(--text-base);
    font-weight: 600;
    letter-spacing: -0.01em;
  }

  .product-blurb {
    font-size: var(--text-xs);
    color: var(--c-ink-2);
    line-height: 1.4;
    min-height: 2.8em;
  }

  .product-editions {
    display: flex;
    gap: 5px;
    margin-top: 8px;
  }

  .edition {
    padding: 1px 6px;
    border-radius: var(--r-sm);
    background: var(--c-surface-2);
    font-family: var(--font-mono);
    font-size: 10px;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--c-ink-2);
  }

  .count {
    font-size: var(--text-2xs);
  }

  .head-right {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .bind-error {
    margin-bottom: 10px;
  }

  .unbind {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    margin-right: -4px;
    border-radius: var(--r-sm);
    color: var(--c-ink-3);
    opacity: 0;
    transition:
      opacity var(--t-fast) var(--e-out),
      background-color var(--t-fast) var(--e-out),
      color var(--t-fast) var(--e-out);
  }

  .binding-row:hover .unbind,
  .unbind:focus-visible {
    opacity: 1;
  }

  .unbind:hover {
    background: color-mix(in srgb, var(--c-danger) 12%, transparent);
    color: var(--c-danger);
  }

  .bindings {
    overflow: hidden;
  }

  .binding-row {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 16px;
    color: var(--c-ink-2);
    transition: background-color var(--t-fast) var(--e-out);
  }

  .binding-row + .binding-row {
    border-top: 1px solid var(--c-line);
  }

  .binding-row:hover {
    background: var(--c-surface-2);
  }

  .binding-path {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--c-ink);
    font-size: var(--text-sm);
  }

  .binding-empty {
    padding: 18px 16px;
    font-size: var(--text-sm);
  }

  .health {
    overflow: hidden;
  }

  .health-row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px 16px;
    font-size: var(--text-sm);
    color: var(--c-ink);
  }

  .health-row + .health-row {
    border-top: 1px solid var(--c-line);
  }

  .health-row.ok {
    color: var(--c-ok);
  }

  .health-row.muted {
    color: var(--c-ink-2);
  }

  .sev {
    flex: none;
    width: 7px;
    height: 7px;
    border-radius: 50%;
  }

  .sev.error {
    background: var(--c-danger);
  }

  .sev.warn {
    background: var(--c-warn);
  }

  .health-msg {
    flex: 1;
    min-width: 0;
  }

  .sev-label {
    font-size: var(--text-2xs);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--c-ink-3);
  }

  @media (max-width: 980px) {
    .products {
      grid-template-columns: repeat(3, minmax(0, 1fr));
    }
    .hero-grid {
      grid-template-columns: 1fr 1fr;
    }
  }
</style>
