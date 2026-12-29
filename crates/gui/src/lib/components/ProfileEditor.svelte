<script lang="ts">
  import { tick, untrack } from 'svelte';
  import Modal from '../ui/Modal.svelte';
  import Icon from '../ui/Icon.svelte';
  import { deleteProfile, saveProfile, type ProfileDraft } from '../actions';
  import { toast } from '../toast.svelte';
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

  type ConfirmKind = 'discard' | 'delete';

  let {
    profile,
    boundDirs = [],
    onclose,
    onsaved,
  }: {
    profile: Profile | null;
    boundDirs?: string[];
    onclose: () => void;
    onsaved: (next: AppState, name: string) => void;
  } = $props();

  const seed = untrack(() => profile);
  const isEdit = seed !== null;
  const boundPaths = untrack(() => [...boundDirs]);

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
  let errorEl = $state<HTMLDivElement | null>(null);
  let busy = $state(false);
  let confirm = $state<ConfirmKind | null>(null);
  let confirmReturnFocus: HTMLElement | null = null;

  function snapshot(): string {
    return JSON.stringify({
      name,
      providerOn,
      baseUrl,
      apiKeyEnv,
      model,
      servers: servers.map(({ key: _key, ...rest }) => rest),
      skills,
    });
  }

  const initialSnapshot = untrack(snapshot);
  let dirty = $derived(snapshot() !== initialSnapshot);

  // Dialog chrome reflects the pending confirmation so the title always matches the content.
  const modalTitle = $derived(
    confirm === 'delete' ? 'Delete profile?' : confirm === 'discard' ? 'Discard unsaved changes?' : isEdit ? 'Edit profile' : 'New profile',
  );
  const modalSubtitle = $derived(
    confirm
      ? undefined
      : isEdit
        ? 'Changes apply everywhere this profile is bound.'
        : 'Provider, MCP servers and skills travel together.',
  );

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

  async function showError(message: string) {
    error = message;
    await tick();
    errorEl?.focus();
  }

  function requestClose() {
    if (busy) return;
    if (confirm) {
      cancelConfirm();
      return;
    }
    if (dirty) {
      openConfirm('discard');
      return;
    }
    onclose();
  }

  async function openConfirm(kind: ConfirmKind) {
    confirmReturnFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    confirm = kind;
    await tick();
    // Focus the safe choice; destructive actions never receive default focus.
    document.getElementById('confirm-cancel')?.focus();
  }

  async function cancelConfirm() {
    confirm = null;
    await tick();
    if (confirmReturnFocus?.isConnected && confirmReturnFocus !== document.body) {
      confirmReturnFocus.focus();
    } else {
      document.getElementById('profile-name-input')?.focus();
    }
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
      await showError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      busy = false;
    }
  }

  async function handleDelete() {
    if (!seed) return;
    error = null;
    busy = true;
    try {
      const next = await deleteProfile(seed.name);
      toast(`Deleted profile “${seed.name}”`);
      onsaved(next, '');
    } catch (cause) {
      confirm = null;
      await showError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      busy = false;
    }
  }
</script>

<Modal title={modalTitle} subtitle={modalSubtitle} onclose={requestClose}>
  {#if confirm === 'delete'}
    <div class="flex flex-col gap-2 py-1">
      <p class="text-base font-medium text-ink">Delete the profile “{seed?.name}”?</p>
      {#if boundPaths.length}
        <p class="muted text-sm leading-[1.55]">
          It is still bound to {boundPaths.length}
          {boundPaths.length === 1 ? 'directory' : 'directories'}. Unbind it from Overview first, then delete
          the profile.
        </p>
        <ul class="m-0 mt-0.5 flex list-none flex-col gap-1 p-0 text-xs text-ink-2">
          {#each boundPaths as path (path)}
            <li class="mono">{path}</li>
          {/each}
        </ul>
      {:else}
        <p class="muted text-sm leading-[1.55]">
          This removes the profile from config.toml. Files already written to projects are not changed.
        </p>
      {/if}
    </div>
  {:else if confirm === 'discard'}
    <div class="flex flex-col gap-2 py-1">
      <p class="text-base font-medium text-ink">Your edits to “{name.trim() || 'this profile'}” have not been saved.</p>
      <p class="muted text-sm leading-[1.55]">Discarding keeps the profile exactly as it was before you opened this dialog.</p>
    </div>
  {:else}
    <form
      id="profile-form"
      class="flex flex-col gap-4.5"
      onsubmit={handleSubmit}
      oninput={() => {
        if (error) error = null;
      }}
    >
      {#if error}
        <div class="form-error" role="alert" tabindex="-1" bind:this={errorEl}>{error}</div>
      {/if}

      <div class="field">
        <label class="label" for="profile-name-input">Profile name</label>
        <input
          id="profile-name-input"
          class="input"
          bind:value={name}
          placeholder="work"
          autocomplete="off"
          data-autofocus
        />
      </div>

      <div class="flex min-w-0 flex-col gap-2.5 border-t border-line pt-4" role="group" aria-labelledby="provider-group-label">
        <div class="mb-0.5 flex items-center justify-between gap-3">
          <span class="label" id="provider-group-label">Provider</span>
          <label class="switch">
            <input type="checkbox" bind:checked={providerOn} />
            <span class="switch-track" aria-hidden="true"><span class="switch-thumb"></span></span>
            <span>Override default endpoint</span>
          </label>
        </div>
        {#if providerOn}
          <div class="grid grid-cols-2 gap-2.5 max-[560px]:grid-cols-1">
            <div class="field">
              <label class="sub-label" for="provider-base-url">Base URL</label>
              <input
                id="provider-base-url"
                class="input mono"
                bind:value={baseUrl}
                placeholder="https://api.example.com"
              />
            </div>
            <div class="field">
              <label class="sub-label" for="provider-api-key">API key env</label>
              <input
                id="provider-api-key"
                class="input mono"
                bind:value={apiKeyEnv}
                placeholder="ANTHROPIC_API_KEY"
                aria-describedby="provider-api-key-hint"
              />
            </div>
            <div class="field col-span-full">
              <label class="sub-label" for="provider-model">Model</label>
              <input id="provider-model" class="input mono" bind:value={model} placeholder="optional" />
            </div>
            <p id="provider-api-key-hint" class="hint col-span-full">
              Name of the environment variable that holds the key. Secrets are never written to config.
            </p>
          </div>
        {:else}
          <p class="hint">This profile keeps each product's default provider.</p>
        {/if}
      </div>

      <div class="flex min-w-0 flex-col gap-2.5 border-t border-line pt-4" role="group" aria-labelledby="mcp-group-label">
        <div class="mb-0.5 flex items-center justify-between gap-3">
          <span class="label" id="mcp-group-label">MCP servers</span>
          <span class="font-mono text-2xs text-ink-3">{servers.length}</span>
        </div>
        {#each servers as server, index (server.key)}
          <div class="flex flex-col gap-2.5 rounded-md border border-line bg-surface p-3">
            <div class="flex items-center gap-2">
              <span class="flex-1 text-xs font-semibold text-ink-2">Server {index + 1}</span>
              <div class="seg transport" role="group" aria-label={`Server ${index + 1} transport`} style="--idx: {server.mode === 'remote' ? 1 : 0}; --count: 2">
                <span class="seg-thumb"></span>
                <button
                  type="button"
                  class={{ on: server.mode === 'stdio' }}
                  aria-pressed={server.mode === 'stdio'}
                  onclick={() => (server.mode = 'stdio')}
                >
                  stdio
                </button>
                <button
                  type="button"
                  class={{ on: server.mode === 'remote' }}
                  aria-pressed={server.mode === 'remote'}
                  onclick={() => (server.mode = 'remote')}
                >
                  remote
                </button>
              </div>
              <button
                type="button"
                class="icon-btn danger"
                aria-label={`Remove server ${index + 1}`}
                title="Remove server"
                onclick={() => removeServer(server.key)}
              >
                <Icon name="x" size={14} />
              </button>
            </div>
            <div class="field">
              <label class="sub-label" for={`mcp-${server.key}-name`}>Name</label>
              <input
                id={`mcp-${server.key}-name`}
                class="input"
                placeholder="name"
                bind:value={server.name}
              />
            </div>
            {#if server.mode === 'remote'}
              <div class="field">
                <label class="sub-label" for={`mcp-${server.key}-url`}>URL</label>
                <input
                  id={`mcp-${server.key}-url`}
                  class="input mono"
                  placeholder="https://example.com/mcp"
                  bind:value={server.url}
                />
              </div>
            {:else}
              <div class="grid grid-cols-2 gap-2.5 max-[560px]:grid-cols-1">
                <div class="field">
                  <label class="sub-label" for={`mcp-${server.key}-command`}>Command</label>
                  <input
                    id={`mcp-${server.key}-command`}
                    class="input mono"
                    placeholder="uvx"
                    bind:value={server.command}
                  />
                </div>
                <div class="field">
                  <label class="sub-label" for={`mcp-${server.key}-args`}>Arguments</label>
                  <input
                    id={`mcp-${server.key}-args`}
                    class="input mono"
                    placeholder="space separated"
                    bind:value={server.args}
                  />
                </div>
              </div>
              <div class="field">
                <label class="sub-label" for={`mcp-${server.key}-env`}>Environment</label>
                <textarea
                  id={`mcp-${server.key}-env`}
                  class="input mono min-h-[52px]"
                  placeholder="KEY=VALUE per line"
                  bind:value={server.env}
                ></textarea>
              </div>
            {/if}
          </div>
        {/each}
        <button type="button" class="btn ghost sm self-start" onclick={addServer}>
          <Icon name="plus" size={13} /> Add server
        </button>
      </div>

      <div class="flex min-w-0 flex-col gap-2.5 border-t border-line pt-4" role="group" aria-labelledby="skills-group-label">
        <div class="mb-0.5 flex items-center justify-between gap-3">
          <span class="label" id="skills-group-label">Skills</span>
          <span class="font-mono text-2xs text-ink-3">{skills.length}</span>
        </div>
        <div class="flex flex-wrap items-center gap-1.5 rounded-sm border border-line bg-surface px-2 py-1.5 transition-[border-color,box-shadow] duration-120 ease-soft focus-within:border-accent focus-within:ring-[3px] focus-within:ring-accent-soft">
          {#each skills as skill (skill)}
            <span class="pill accent mono">
              {skill}
              <button
                type="button"
                class="-mr-1 grid size-4 place-items-center rounded-full opacity-65 transition-[opacity,background-color] duration-120 ease-soft hover:bg-accent/20 hover:opacity-100"
                aria-label={`Remove ${skill}`}
                onclick={() => (skills = skills.filter((item) => item !== skill))}
              >
                <Icon name="x" size={10} />
              </button>
            </span>
          {/each}
          <input
            class="h-[26px] min-w-[150px] flex-1 border-0 bg-transparent text-sm text-ink outline-none placeholder:text-ink-3"
            aria-label="Add skill"
            placeholder={skills.length ? 'Add skill…' : 'Type a skill name'}
            bind:value={skillInput}
            onkeydown={onSkillKey}
            onblur={addSkill}
          />
        </div>
        <p class="hint">Press Enter or comma to add a skill. Backspace removes the last one.</p>
      </div>
    </form>
  {/if}

  {#snippet footer()}
    {#if confirm === 'delete'}
      <span class="flex-1"></span>
      <button type="button" id="confirm-cancel" class="btn ghost" onclick={cancelConfirm} disabled={busy}>
        Keep profile
      </button>
      <button
        type="button"
        class="btn danger-solid"
        onclick={handleDelete}
        disabled={busy || boundPaths.length > 0}
        title={boundPaths.length ? 'Unbind the directory first' : undefined}
      >
        {busy ? 'Deleting…' : 'Delete profile'}
      </button>
    {:else if confirm === 'discard'}
      <span class="flex-1"></span>
      <button type="button" id="confirm-cancel" class="btn ghost" onclick={cancelConfirm}>
        Keep editing
      </button>
      <button type="button" class="btn danger-solid" onclick={onclose}>Discard changes</button>
    {:else}
      {#if isEdit}
        <button type="button" class="btn danger" onclick={() => openConfirm('delete')} disabled={busy}>
          <Icon name="trash" size={13} /> Delete profile
        </button>
      {/if}
      <span class="flex-1"></span>
      <button type="button" class="btn ghost" onclick={requestClose} disabled={busy}>Cancel</button>
      <button type="submit" form="profile-form" class="btn primary" disabled={busy}>
        {busy ? 'Saving…' : isEdit ? 'Save changes' : 'Create profile'}
      </button>
    {/if}
  {/snippet}
</Modal>

