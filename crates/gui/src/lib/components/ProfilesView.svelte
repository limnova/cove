<script lang="ts">
  import { fly } from 'svelte/transition';
  import Icon from '../ui/Icon.svelte';
  import { hostOf } from '../binding';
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
  let selected = $derived(
    profiles.find((profile) => profile.name === selectedName) ?? profiles[0] ?? null,
  );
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

  function handleSaved(next: AppState, name: string) {
    editing = null;
    if (name) selectedName = name;
    onsaved(next);
  }
</script>

<div class="view-head">
  <div>
    <div class="eyebrow">CONFIGURATION</div>
    <h1>Profiles</h1>
    <p class="lede">A profile bundles one provider, its MCP servers, and its skills.</p>
  </div>
  <div class="head-actions">
    <span class="pill mono">{workspace.profiles.length} total</span>
    <button class="btn primary sm" onclick={() => openEditor(null)}>
      <Icon name="plus" size={13} /> New profile
    </button>
  </div>
</div>

<div class="split">
  <div class="list card" role="tablist" aria-label="Profiles">
    {#each profiles as profile (profile.name)}
      <button
        class={{ item: true, active: selected?.name === profile.name }}
        role="tab"
        aria-selected={selected?.name === profile.name}
        onclick={() => (selectedName = profile.name)}
      >
        <span class="item-name">{profile.name}</span>
        <span class="item-host mono">
          {profile.provider ? hostOf(profile.provider.baseUrl) : 'default provider'}
        </span>
        <span class="item-meta">{profile.mcp.length} MCP · {profile.skills.length} skills</span>
      </button>
    {:else}
      <div class="item-empty muted">No profiles yet.</div>
    {/each}
  </div>

  <div class="detail">
    {#if selected}
      {#key selected.name}
        <div class="detail-inner" in:fly={{ y: 8, duration: 220 }}>
          <header class="detail-head card">
            <div>
              <div class="eyebrow">PROFILE</div>
              <h2>{selected.name}</h2>
            </div>
            <div class="detail-actions">
              <span class="pill accent"><Icon name="check" size={12} /> active</span>
              <button class="btn ghost sm" onclick={() => openEditor(selected)}>
                <Icon name="pencil" size={13} /> Edit
              </button>
            </div>
          </header>

          <section class="panel card">
            <div class="panel-head">
              <h3>Provider</h3>
              <span class="eyebrow">ENDPOINT</span>
            </div>
            {#if selected.provider}
              <dl class="kv">
                <div class="row">
                  <dt>Base URL</dt>
                  <dd class="mono">{selected.provider.baseUrl}</dd>
                </div>
                <div class="row">
                  <dt>API key</dt>
                  <dd><span class="pill mono">{selected.provider.apiKeyEnv}</span></dd>
                </div>
                <div class="row">
                  <dt>Model</dt>
                  <dd class="mono">{selected.provider.model ?? '—'}</dd>
                </div>
              </dl>
            {:else}
              <p class="none muted">No provider override. Each product uses its own default.</p>
            {/if}
          </section>

          <section class="panel card">
            <div class="panel-head">
              <h3>MCP servers</h3>
              <span class="eyebrow">{selected.mcp.length} ATTACHED</span>
            </div>
            {#if selected.mcp.length}
              <ul class="servers">
                {#each selected.mcp as server (server.name)}
                  <li class="server">
                    <span class="server-icon"><Icon name="terminal" size={14} /></span>
                    <div class="server-body">
                      <div class="server-top">
                        <span class="server-name">{server.name}</span>
                        <span class="server-type mono">{server.url ? 'remote' : 'stdio'}</span>
                      </div>
                      <div class="server-line mono">{serverLine(server)}</div>
                      {#if Object.keys(server.env).length}
                        <div class="server-env mono">env · {Object.keys(server.env).join(', ')}</div>
                      {/if}
                    </div>
                  </li>
                {/each}
              </ul>
            {:else}
              <p class="none muted">No MCP servers in this profile.</p>
            {/if}
          </section>

          <div class="two-col">
            <section class="panel card">
              <div class="panel-head">
                <h3>Skills</h3>
                <span class="eyebrow">{selected.skills.length}</span>
              </div>
              {#if selected.skills.length}
                <div class="chips">
                  {#each selected.skills as skill (skill)}
                    <span class="pill accent mono">{skill}</span>
                  {/each}
                </div>
              {:else}
                <p class="none muted">No skills selected.</p>
              {/if}
            </section>

            <section class="panel card">
              <div class="panel-head">
                <h3>Bound directories</h3>
                <span class="eyebrow">{boundDirs.length}</span>
              </div>
              {#if boundDirs.length}
                <ul class="dirs">
                  {#each boundDirs as dir (dir)}
                    <li class="mono"><Icon name="folder" size={13} /><span>{dir}</span></li>
                  {/each}
                </ul>
              {:else}
                <p class="none muted">Not bound to any directory yet.</p>
              {/if}
            </section>
          </div>
        </div>
      {/key}
    {:else}
      <div class="empty card muted">Create a profile with <span class="mono">cove profile add &lt;name&gt;</span>.</div>
    {/if}
  </div>
</div>

{#if editing}
  {#key editing.key}
    <ProfileEditor
      profile={editing.profile}
      onclose={() => (editing = null)}
      onsaved={handleSaved}
    />
  {/key}
{/if}

<style>
  .head-actions,
  .detail-actions {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .split {
    display: grid;
    grid-template-columns: 264px minmax(0, 1fr);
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

  .item-host {
    font-size: 11px;
    color: var(--c-ink-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .item-meta {
    margin-top: 3px;
    font-size: var(--text-2xs);
    color: var(--c-ink-3);
  }

  .item-empty {
    padding: 16px 12px;
    font-size: var(--text-sm);
  }

  .detail-inner {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .detail-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 18px 20px;
  }

  .detail-head h2 {
    margin-top: 4px;
    font-size: var(--text-2xl);
    letter-spacing: -0.03em;
  }

  .panel {
    padding: 16px 20px 18px;
  }

  .panel-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    margin-bottom: 10px;
  }

  .panel-head h3 {
    font-size: var(--text-base);
    font-weight: 600;
    letter-spacing: -0.01em;
  }

  .kv {
    margin: 0;
  }

  .row {
    display: grid;
    grid-template-columns: 110px minmax(0, 1fr);
    align-items: baseline;
    gap: 12px;
    padding: 8px 0;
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
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: var(--text-sm);
  }

  .servers {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  .server {
    display: flex;
    gap: 12px;
    padding: 11px 0;
  }

  .server + .server {
    border-top: 1px solid var(--c-line);
  }

  .server-icon {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    flex: none;
    margin-top: 1px;
    border-radius: var(--r-sm);
    background: var(--c-surface-2);
    color: var(--c-ink-2);
  }

  .server-body {
    min-width: 0;
    flex: 1;
  }

  .server-top {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .server-name {
    font-weight: 600;
    font-size: var(--text-base);
    letter-spacing: -0.01em;
  }

  .server-type {
    padding: 0 6px;
    border-radius: var(--r-sm);
    background: var(--c-surface-2);
    font-size: 10px;
    letter-spacing: 0.05em;
    text-transform: uppercase;
    color: var(--c-ink-2);
  }

  .server-line {
    margin-top: 2px;
    font-size: var(--text-xs);
    color: var(--c-ink-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .server-env {
    margin-top: 3px;
    font-size: var(--text-2xs);
    color: var(--c-ink-3);
  }

  .two-col {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 12px;
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .dirs {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .dirs li {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: var(--text-xs);
    color: var(--c-ink-2);
    min-width: 0;
  }

  .dirs span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .none {
    font-size: var(--text-sm);
    padding: 4px 0;
  }

  .empty {
    padding: 22px;
  }

  @media (max-width: 980px) {
    .split {
      grid-template-columns: 1fr;
    }
    .two-col {
      grid-template-columns: 1fr;
    }
  }
</style>
