<script lang="ts">
  import { fly } from 'svelte/transition';
  import Icon from '../ui/Icon.svelte';
  import { hostOf, resolveProfile } from '../binding';
  import { toast } from '../toast.svelte';
  import ProfileEditor from './ProfileEditor.svelte';
  import type { AppState, McpServer, Profile } from '../types';

  let {
    state: workspace,
    onsaved,
  }: {
    state: AppState;
    onsaved: (next: AppState) => void;
  } = $props();

  let selectedName = $state('');
  let editorSeq = 0;
  let editing = $state<{ key: number; profile: Profile | null } | null>(null);
  let profiles = $derived(workspace.profiles);
  let currentProfile = $derived(resolveProfile(workspace, workspace.cwd));
  let selected = $derived(profiles.find((profile) => profile.name === selectedName) ?? profiles[0] ?? null);
  let selectedIndex = $derived(selected ? profiles.findIndex((profile) => profile.name === selected.name) : -1);
  let boundDirs = $derived(
    selected ? workspace.bindings.filter((binding) => binding.profile === selected?.name).map((binding) => binding.path) : [],
  );

  function serverLine(server: McpServer): string {
    if (server.url) return server.url;
    return [server.command ?? '', ...server.args].join(' ').trim();
  }

  function openEditor(profile: Profile | null) {
    editing = { key: ++editorSeq, profile };
  }

  function onTabKey(event: KeyboardEvent, index: number) {
    const last = profiles.length - 1;
    let nextIndex = -1;
    if (event.key === 'ArrowDown') nextIndex = index === last ? 0 : index + 1;
    else if (event.key === 'ArrowUp') nextIndex = index === 0 ? last : index - 1;
    else if (event.key === 'Home') nextIndex = 0;
    else if (event.key === 'End') nextIndex = last;
    if (nextIndex < 0) return;
    event.preventDefault();
    const next = profiles[nextIndex];
    if (!next) return;
    selectedName = next.name;
    document.getElementById(`profile-tab-${nextIndex}`)?.focus();
  }

  function handleSaved(next: AppState, name: string) {
    const wasEdit = Boolean(editing?.profile);
    editing = null;
    if (name) {
      selectedName = name;
      toast(wasEdit ? `Saved profile “${name}”` : `Created profile “${name}”`);
    }
    onsaved(next);
  }
</script>

<div class="view-head">
  <div>
    <div class="eyebrow">CONFIGURATION</div>
    <h1>Profiles</h1>
    <p class="lede">A profile bundles one provider, its MCP servers, and its skills.</p>
  </div>
  <div class="flex items-center gap-2">
    <span class="pill mono">{workspace.profiles.length} total</span>
    <button class="btn primary sm" onclick={() => openEditor(null)}>
      <Icon name="plus" size={13} /> New profile
    </button>
  </div>
</div>

{#if profiles.length === 0}
  <section class="card flex flex-col items-center gap-2 px-6 py-11 text-center" style="--i: 0">
    <span class="mb-1 grid size-10 place-items-center rounded-md bg-surface-2 text-ink-2"><Icon name="profiles" size={20} /></span>
    <h2 class="text-lg tracking-[-0.01em]">No profiles yet</h2>
    <p class="muted max-w-[380px] text-sm leading-[1.55]">
      A profile bundles a provider, MCP servers, and skills, so every directory can switch setup in one step.
    </p>
    <button class="btn primary mt-2" onclick={() => openEditor(null)}>
      <Icon name="plus" size={13} /> New profile
    </button>
  </section>
{:else}
  <div class="grid grid-cols-[264px_minmax(0,1fr)] items-start gap-5 max-[980px]:grid-cols-1">
    <div class="card flex flex-col gap-0.5 p-1.5" role="tablist" aria-label="Profiles" aria-orientation="vertical">
      {#each profiles as profile, index (profile.name)}
        <button
          id={`profile-tab-${index}`}
          class={['rail-item group flex flex-col items-stretch gap-0.5 rounded-sm py-[11px] pr-3 pl-3.5 text-left', selected?.name === profile.name && 'active']}
          role="tab"
          aria-selected={selected?.name === profile.name}
          aria-controls="profile-detail"
          tabindex={selected?.name === profile.name ? 0 : -1}
          onclick={() => (selectedName = profile.name)}
          onkeydown={(event) => onTabKey(event, index)}
        >
          <span class="flex min-w-0 items-center gap-1.5">
            <span class="truncate text-base font-semibold tracking-[-0.01em] group-[.active]:text-accent">{profile.name}</span>
            {#if currentProfile?.name === profile.name}
              <span class="size-1.5 flex-none rounded-full bg-accent" aria-hidden="true"></span>
              <span class="sr-only">used in this directory</span>
            {/if}
          </span>
          <span class="mono truncate text-[11px] text-ink-2">
            {profile.provider ? hostOf(profile.provider.baseUrl) : 'default provider'}
          </span>
          <span class="mt-[3px] text-2xs text-ink-3">{profile.mcp.length} MCP · {profile.skills.length} skills</span>
        </button>
      {/each}
    </div>

    <div
      class="min-w-0"
      id="profile-detail"
      role="tabpanel"
      aria-labelledby={selectedIndex >= 0 ? `profile-tab-${selectedIndex}` : undefined}
    >
      {#if selected}
        {#key selected.name}
          <div class="flex flex-col gap-3" in:fly={{ y: 8, duration: 220 }}>
            <header class="card flex items-center justify-between gap-3 px-5 py-4.5">
              <div>
                <div class="eyebrow">PROFILE</div>
                <h2 class="mt-1 text-2xl tracking-[-0.03em]">{selected.name}</h2>
              </div>
              <div class="flex items-center gap-2">
                {#if currentProfile?.name === selected.name}
                  <span class="pill accent"><Icon name="check" size={12} /> used in this directory</span>
                {/if}
                <button class="btn ghost sm" onclick={() => openEditor(selected)}>
                  <Icon name="pencil" size={13} /> Edit
                </button>
              </div>
            </header>

            <section class="card px-5 pt-4 pb-4.5">
              <div class="mb-2.5 flex items-baseline justify-between">
                <h3 class="text-base font-semibold tracking-[-0.01em]">Provider</h3>
                <span class="eyebrow">ENDPOINT</span>
              </div>
              {#if selected.provider}
                <dl class="m-0 divide-y divide-line">
                  <div class="grid grid-cols-[110px_minmax(0,1fr)] items-baseline gap-3 py-2">
                    <dt class="text-sm text-ink-2">Base URL</dt>
                    <dd class="mono m-0 min-w-0 truncate text-sm">{selected.provider.baseUrl}</dd>
                  </div>
                  <div class="grid grid-cols-[110px_minmax(0,1fr)] items-baseline gap-3 py-2">
                    <dt class="text-sm text-ink-2">API key</dt>
                    <dd class="m-0 min-w-0 truncate text-sm"><span class="pill mono">{selected.provider.apiKeyEnv}</span></dd>
                  </div>
                  <div class="grid grid-cols-[110px_minmax(0,1fr)] items-baseline gap-3 py-2">
                    <dt class="text-sm text-ink-2">Model</dt>
                    <dd class="mono m-0 min-w-0 truncate text-sm">{selected.provider.model ?? '—'}</dd>
                  </div>
                </dl>
              {:else}
                <p class="muted py-1 text-sm">No provider override. Each product uses its own default.</p>
              {/if}
            </section>

            <section class="card px-5 pt-4 pb-4.5">
              <div class="mb-2.5 flex items-baseline justify-between">
                <h3 class="text-base font-semibold tracking-[-0.01em]">MCP servers</h3>
                <span class="eyebrow">{selected.mcp.length} ATTACHED</span>
              </div>
              {#if selected.mcp.length}
                <ul class="m-0 list-none divide-y divide-line p-0">
                  {#each selected.mcp as server (server.name)}
                    <li class="flex gap-3 py-[11px]">
                      <span class="mt-px grid size-7 flex-none place-items-center rounded-sm bg-surface-2 text-ink-2"><Icon name="terminal" size={14} /></span>
                      <div class="min-w-0 flex-1">
                        <div class="flex items-center gap-2">
                          <span class="text-base font-semibold tracking-[-0.01em]">{server.name}</span>
                          <span class="mono rounded-sm bg-surface-2 px-1.5 text-[10px] tracking-[0.05em] text-ink-2 uppercase">{server.url ? 'remote' : 'stdio'}</span>
                        </div>
                        <div class="mono mt-0.5 truncate text-xs text-ink-2">{serverLine(server)}</div>
                        {#if Object.keys(server.env).length}
                          <div class="mono mt-[3px] text-2xs text-ink-3">env · {Object.keys(server.env).join(', ')}</div>
                        {/if}
                      </div>
                    </li>
                  {/each}
                </ul>
              {:else}
                <p class="muted py-1 text-sm">No MCP servers in this profile.</p>
              {/if}
            </section>

            <div class="grid grid-cols-2 gap-3 max-[980px]:grid-cols-1">
              <section class="card px-5 pt-4 pb-4.5">
                <div class="mb-2.5 flex items-baseline justify-between">
                  <h3 class="text-base font-semibold tracking-[-0.01em]">Skills</h3>
                  <span class="eyebrow">{selected.skills.length}</span>
                </div>
                {#if selected.skills.length}
                  <div class="flex flex-wrap gap-1.5">
                    {#each selected.skills as skill (skill)}
                      <span class="pill accent mono">{skill}</span>
                    {/each}
                  </div>
                {:else}
                  <p class="muted py-1 text-sm">No skills selected.</p>
                {/if}
              </section>

              <section class="card px-5 pt-4 pb-4.5">
                <div class="mb-2.5 flex items-baseline justify-between">
                  <h3 class="text-base font-semibold tracking-[-0.01em]">Bound directories</h3>
                  <span class="eyebrow">{boundDirs.length}</span>
                </div>
                {#if boundDirs.length}
                  <ul class="m-0 flex list-none flex-col gap-2 p-0">
                    {#each boundDirs as dir (dir)}
                      <li class="mono flex min-w-0 items-center gap-2 text-xs text-ink-2" title={dir}>
                        <span class="flex-none"><Icon name="folder" size={13} /></span><span class="truncate">{dir}</span>
                      </li>
                    {/each}
                  </ul>
                {:else}
                  <p class="muted py-1 text-sm">Not bound to any directory yet.</p>
                {/if}
              </section>
            </div>
          </div>
        {/key}
      {/if}
    </div>
  </div>
{/if}

{#if editing}
  {#key editing.key}
    <ProfileEditor
      profile={editing.profile}
      boundDirs={editing.profile
        ? workspace.bindings
            .filter((binding) => binding.profile === editing?.profile?.name)
            .map((binding) => binding.path)
        : []}
      onclose={() => (editing = null)}
      onsaved={handleSaved}
    />
  {/key}
{/if}
