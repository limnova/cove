<script lang="ts">
  import { untrack } from 'svelte';
  import Modal from '../ui/Modal.svelte';
  import Icon from '../ui/Icon.svelte';
  import { deleteProfile, saveProfile, type ProfileDraft } from '../actions';
  import type { AppState, McpServer, Profile } from '../types';

  type ServerDraft = {
    key: number;
    name: string;
    mode: 'stdio' | 'remote';
    command: string;
    args: string;
    env: string;
    url: string;
  };

  let {
    profile,
    onclose,
    onsaved,
  }: {
    profile: Profile | null;
    onclose: () => void;
    onsaved: (next: AppState, name: string) => void;
  } = $props();

  const seed = untrack(() => profile);
  const isEdit = seed !== null;

  let nextKey = 1;
  let name = $state(seed?.name ?? '');
  let providerOn = $state(Boolean(seed?.provider));
  let baseUrl = $state(seed?.provider?.baseUrl ?? '');
  let apiKeyEnv = $state(seed?.provider?.apiKeyEnv ?? '');
  let model = $state(seed?.provider?.model ?? '');
  let servers = $state<ServerDraft[]>(
    (seed?.mcp ?? []).map((server) => ({
      key: nextKey++,
      name: server.name,
      mode: server.url ? 'remote' : 'stdio',
      command: server.command ?? '',
      args: server.args.join(' '),
      env: Object.entries(server.env)
        .map(([k, v]) => `${k}=${v}`)
        .join('\n'),
      url: server.url ?? '',
    })),
  );
  let skills = $state<string[]>([...(seed?.skills ?? [])]);
  let skillInput = $state('');
  let error = $state<string | null>(null);
  let busy = $state(false);
  let confirmingDelete = $state(false);

  function addSkill() {
    const value = skillInput.trim();
    if (value && !skills.includes(value)) skills = [...skills, value];
    skillInput = '';
  }

  function onSkillKey(event: KeyboardEvent) {
    if (event.key === 'Enter' || event.key === ',') {
      event.preventDefault();
      addSkill();
    } else if (event.key === 'Backspace' && !skillInput && skills.length) {
      skills = skills.slice(0, -1);
    }
  }

  function addServer() {
    servers = [
      ...servers,
      { key: nextKey++, name: '', mode: 'stdio', command: '', args: '', env: '', url: '' },
    ];
  }

  function removeServer(key: number) {
    servers = servers.filter((server) => server.key !== key);
  }

  function parseEnv(text: string): Record<string, string> {
    const env: Record<string, string> = {};
    for (const raw of text.split('\n')) {
      const line = raw.trim();
      if (!line) continue;
      const eq = line.indexOf('=');
      if (eq <= 0) throw new Error(`Invalid env line "${line}" (expected KEY=VALUE)`);
      env[line.slice(0, eq).trim()] = line.slice(eq + 1).trim();
    }
    return env;
  }

  function buildMcp(): McpServer[] {
    return servers.map((server, index) => {
      const label = server.name.trim() || `#${index + 1}`;
      if (!server.name.trim()) throw new Error(`MCP server ${label} needs a name`);
      if (server.mode === 'remote') {
        if (!server.url.trim()) throw new Error(`MCP server \`${label}\` needs a URL`);
        return { name: server.name.trim(), args: [], env: {}, url: server.url.trim() };
      }
      if (!server.command.trim()) throw new Error(`MCP server \`${label}\` needs a command`);
      return {
        name: server.name.trim(),
        command: server.command.trim(),
        args: server.args.trim().split(/\s+/).filter(Boolean),
        env: parseEnv(server.env),
        url: null,
      };
    });
  }

  function buildDraft(): ProfileDraft {
    if (!name.trim()) throw new Error('Profile name is required.');
    if (providerOn && (!baseUrl.trim() || !apiKeyEnv.trim())) {
      throw new Error('Provider needs both a base URL and an API key env name.');
    }
    return {
      originalName: seed?.name ?? null,
      name: name.trim(),
      provider: providerOn
        ? { baseUrl: baseUrl.trim(), apiKeyEnv: apiKeyEnv.trim(), model: model.trim() || null }
        : null,
      skills,
      mcp: buildMcp(),
    };
  }

  async function handleSubmit(event: SubmitEvent) {
    event.preventDefault();
    error = null;
    busy = true;
    try {
      const draft = buildDraft();
      const next = await saveProfile(draft);
      onsaved(next, draft.name);
    } catch (cause) {
      error = cause instanceof Error ? cause.message : String(cause);
    } finally {
      busy = false;
    }
  }

  async function handleDelete() {
    if (!seed) return;
    if (!confirmingDelete) {
      confirmingDelete = true;
      return;
    }
    error = null;
    busy = true;
    try {
      const next = await deleteProfile(seed.name);
      onsaved(next, '');
    } catch (cause) {
      error = cause instanceof Error ? cause.message : String(cause);
      confirmingDelete = false;
    } finally {
      busy = false;
    }
  }
</script>

<Modal
  title={isEdit ? 'Edit profile' : 'New profile'}
  subtitle={isEdit
    ? 'Changes apply everywhere this profile is bound.'
    : 'Provider, MCP servers and skills travel together.'}
  {onclose}
>
  <form class="form" onsubmit={handleSubmit}>
    {#if error}
      <div class="form-error" role="alert">{error}</div>
    {/if}

    <label class="field">
      <span class="label">Name</span>
      <input class="input" bind:value={name} placeholder="work" autocomplete="off" />
    </label>

    <div class="group">
      <div class="group-head">
        <span class="label">Provider</span>
        <label class="switch">
          <input type="checkbox" bind:checked={providerOn} />
          <span>Override default endpoint</span>
        </label>
      </div>
      {#if providerOn}
        <div class="grid-2">
          <label class="field">
            <span class="sub-label">Base URL</span>
            <input class="input mono" bind:value={baseUrl} placeholder="https://api.example.com" />
          </label>
          <label class="field">
            <span class="sub-label">API key env</span>
            <input class="input mono" bind:value={apiKeyEnv} placeholder="ANTHROPIC_API_KEY" />
          </label>
          <label class="field wide">
            <span class="sub-label">Model</span>
            <input class="input mono" bind:value={model} placeholder="optional" />
          </label>
        </div>
      {:else}
        <p class="hint">This profile keeps each product's default provider.</p>
      {/if}
    </div>

    <div class="group">
      <div class="group-head">
        <span class="label">MCP servers</span>
        <span class="count">{servers.length}</span>
      </div>
      {#each servers as server (server.key)}
        <div class="server">
          <div class="server-row">
            <input class="input" placeholder="name" bind:value={server.name} />
            <div class="mode" role="group" aria-label="Transport">
              <button
                type="button"
                class={{ chip: true, on: server.mode === 'stdio' }}
                onclick={() => (server.mode = 'stdio')}
              >
                stdio
              </button>
              <button
                type="button"
                class={{ chip: true, on: server.mode === 'remote' }}
                onclick={() => (server.mode = 'remote')}
              >
                remote
              </button>
            </div>
            <button
              type="button"
              class="icon-btn"
              aria-label="Remove server"
              onclick={() => removeServer(server.key)}
            >
              <Icon name="x" size={14} />
            </button>
          </div>
          {#if server.mode === 'remote'}
            <input class="input mono" placeholder="https://example.com/mcp" bind:value={server.url} />
          {:else}
            <div class="grid-2">
              <input class="input mono" placeholder="command (e.g. uvx)" bind:value={server.command} />
              <input class="input mono" placeholder="args (space separated)" bind:value={server.args} />
            </div>
            <textarea
              class="input mono env"
              placeholder="env · KEY=VALUE per line"
              bind:value={server.env}
            ></textarea>
          {/if}
        </div>
      {/each}
      <button type="button" class="btn ghost sm add" onclick={addServer}>
        <Icon name="plus" size={13} /> Add server
      </button>
    </div>

    <div class="group">
      <div class="group-head">
        <span class="label">Skills</span>
        <span class="count">{skills.length}</span>
      </div>
      <div class="skill-box">
        {#each skills as skill (skill)}
          <span class="pill accent mono">
            {skill}
            <button
              type="button"
              class="chip-x"
              aria-label={`Remove ${skill}`}
              onclick={() => (skills = skills.filter((item) => item !== skill))}
            >
              <Icon name="x" size={10} />
            </button>
          </span>
        {/each}
        <input
          class="skill-input"
          placeholder={skills.length ? 'Add skill…' : 'Type a skill name and press Enter'}
          bind:value={skillInput}
          onkeydown={onSkillKey}
          onblur={addSkill}
        />
      </div>
    </div>

    <footer class="actions">
      {#if isEdit}
        <button type="button" class="btn danger" onclick={handleDelete} disabled={busy}>
          {confirmingDelete ? 'Click again to delete' : 'Delete profile'}
        </button>
      {/if}
      <span class="spacer"></span>
      <button type="button" class="btn ghost" onclick={onclose}>Cancel</button>
      <button type="submit" class="btn primary" disabled={busy}>
        {busy ? 'Saving…' : isEdit ? 'Save changes' : 'Create profile'}
      </button>
    </footer>
  </form>
</Modal>

<style>
  .form {
    display: flex;
    flex-direction: column;
    gap: 18px;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }

  .label {
    font-size: var(--text-xs);
    font-weight: 600;
    letter-spacing: 0.02em;
    color: var(--c-ink-2);
  }

  .sub-label {
    font-size: var(--text-2xs);
    color: var(--c-ink-3);
  }

  .group {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding-top: 16px;
    border-top: 1px solid var(--c-line);
  }

  .group-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .count {
    font-family: var(--font-mono);
    font-size: var(--text-2xs);
    color: var(--c-ink-3);
  }

  .switch {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    font-size: var(--text-xs);
    color: var(--c-ink-2);
    cursor: pointer;
  }

  .switch input {
    accent-color: var(--c-accent);
    width: 14px;
    height: 14px;
    margin: 0;
  }

  .hint {
    font-size: var(--text-xs);
    color: var(--c-ink-3);
  }

  .grid-2 {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }

  .grid-2 .wide {
    grid-column: 1 / -1;
  }

  .server {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 11px;
    border: 1px solid var(--c-line);
    border-radius: var(--r-md);
    background: var(--c-surface);
  }

  .server-row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    gap: 8px;
    align-items: center;
  }

  .mode {
    display: inline-flex;
    padding: 2px;
    border-radius: var(--r-sm);
    background: var(--c-surface-2);
  }

  .chip {
    height: 24px;
    padding: 0 9px;
    border-radius: 4px;
    font-family: var(--font-mono);
    font-size: 10.5px;
    font-weight: 600;
    color: var(--c-ink-3);
    transition:
      background-color var(--t-fast) var(--e-out),
      color var(--t-fast) var(--e-out);
  }

  .chip.on {
    background: var(--c-surface);
    color: var(--c-ink);
    box-shadow: var(--shadow-1);
  }

  .icon-btn {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border-radius: var(--r-sm);
    color: var(--c-ink-3);
    transition:
      background-color var(--t-fast) var(--e-out),
      color var(--t-fast) var(--e-out);
  }

  .icon-btn:hover {
    background: var(--c-surface-2);
    color: var(--c-danger);
  }

  .env {
    min-height: 52px;
  }

  .add {
    align-self: flex-start;
  }

  .skill-box {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    padding: 6px 8px;
    border: 1px solid var(--c-line);
    border-radius: var(--r-sm);
    background: var(--c-surface);
    transition:
      border-color var(--t-fast) var(--e-out),
      box-shadow var(--t-fast) var(--e-out);
  }

  .skill-box:focus-within {
    border-color: var(--c-accent);
    box-shadow: 0 0 0 3px var(--c-accent-soft);
  }

  .chip-x {
    display: grid;
    place-items: center;
    margin: 0 -4px 0 0;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    color: inherit;
    opacity: 0.65;
    transition:
      opacity var(--t-fast) var(--e-out),
      background-color var(--t-fast) var(--e-out);
  }

  .chip-x:hover {
    opacity: 1;
    background: color-mix(in srgb, var(--c-accent) 18%, transparent);
  }

  .skill-input {
    flex: 1;
    min-width: 150px;
    height: 26px;
    border: 0;
    background: transparent;
    color: var(--c-ink);
    font: inherit;
    font-size: var(--text-sm);
  }

  .skill-input:focus {
    outline: none;
  }

  .skill-input::placeholder {
    color: var(--c-ink-3);
  }

  .actions {
    display: flex;
    align-items: center;
    gap: 8px;
    padding-top: 16px;
    border-top: 1px solid var(--c-line);
  }

  .spacer {
    flex: 1;
  }

  @media (max-width: 560px) {
    .grid-2 {
      grid-template-columns: 1fr;
    }
  }
</style>
