<script lang="ts">
  import { tick, untrack, type Snippet } from 'svelte';
  import { hostOf } from '../binding';
  import ConfirmDialog from '../ui/ConfirmDialog.svelte';
  import Icon from '../ui/Icon.svelte';
  import { bindDirectory, saveProfile, type ProfileDraft } from '../actions';
  import { toast } from '../toast.svelte';
  import { t } from '../i18n.svelte';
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
    state: workspace,
    profile,
    disabled,
    saveAs,
    destination,
    onstatus,
    onsaved,
  }: {
    state: AppState;
    profile: Profile | null;
    disabled: boolean;
    saveAs: boolean;
    destination: Snippet<['projectSettings' | 'projectMcp' | 'projectSkills', boolean]>;
    onstatus: (dirty: boolean, saving: boolean) => void;
    onsaved: (next: AppState) => void;
  } = $props();

  const seed = untrack(() => profile);

  let originalName = $derived(saveAs ? null : seed?.name ?? null);
  let copyName = $state('');
  let name = $state(seed?.name ?? untrack(() => workspace.profiles.some((p) => p.name === 'default') ? '' : 'default'));
  let providerOn = $state(Boolean(seed?.provider));
  let baseUrl = $state(seed?.provider?.baseUrl ?? '');
  let apiKeyEnv = $state(seed?.provider?.apiKeyEnv ?? '');
  let model = $state(seed?.provider?.model ?? '');
  let nextKey = 1;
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
  let fieldErrors = $state<Record<string, string>>({});
  let errorEl = $state<HTMLDivElement | null>(null);
  let busy = $state(false);
  let expanded = $state<number[]>([]);
  let removing = $state<ServerDraft | null>(null);
  let form: HTMLFormElement;
  let addButton: HTMLButtonElement;

  function snapshot(): string {
    return JSON.stringify({
      name,
      provider: providerOn ? { baseUrl, apiKeyEnv, model } : null,
      servers: servers.map(({ key: _key, ...rest }) => rest),
      skills,
    });
  }

  const savedSnapshot = untrack(snapshot);
  let dirty = $derived(snapshot() !== savedSnapshot || Boolean(skillInput.trim()));

  $effect(() => onstatus(dirty, busy));

  $effect(() => {
    if (!saveAs) {
      untrack(() => clearFieldErrors(['profile-name-input']));
      return;
    }
    copyName = `${seed?.name}-copy`;
    void tick().then(() => {
      const input = document.getElementById('profile-name-input') as HTMLInputElement | null;
      input?.focus();
      input?.select();
    });
  });

  function saveShortcut(event: KeyboardEvent) {
    if (!(event.ctrlKey || event.metaKey) || event.key.toLowerCase() !== 's') return;
    event.preventDefault();
    if (!document.documentElement.hasAttribute('data-modal-open') && (dirty || !originalName)) {
      form.requestSubmit();
    }
  }

  function addSkill() {
    const value = skillInput.trim();
    if (value && !skills.includes(value)) skills = [...skills, value];
    skillInput = '';
  }

  function onSkillKey(event: KeyboardEvent) {
    if (event.isComposing) return;
    if (event.key === 'Enter' || event.key === ',') {
      event.preventDefault();
      addSkill();
    } else if (event.key === 'Backspace' && !skillInput && skills.length) {
      skills = skills.slice(0, -1);
    }
  }

  async function addServer() {
    const key = nextKey++;
    servers = [
      ...servers,
      { key, name: '', mode: 'stdio', command: '', args: '', env: '', url: '' },
    ];
    expanded.push(key);
    await tick();
    document.getElementById(`mcp-${key}-name`)?.focus();
  }

  async function removeServer() {
    if (!removing) return;
    const key = removing.key;
    servers = servers.filter((server) => server.key !== key);
    expanded = expanded.filter((id) => id !== key);
    clearFieldErrors(Object.keys(fieldErrors).filter((id) => id.startsWith(`mcp-${key}-`)));
    removing = null;
    await tick();
    addButton.focus();
  }

  function changeMode(server: ServerDraft, mode: ServerDraft['mode']) {
    server.mode = mode;
    clearFieldErrors(['command', 'url', 'env'].map((field) => `mcp-${server.key}-${field}`));
  }

  function parseEnv(text: string): Record<string, string> {
    const env: Record<string, string> = {};
    for (const raw of text.split('\n')) {
      const line = raw.trim();
      if (!line) continue;
      const eq = line.indexOf('=');
      if (eq <= 0) throw new Error(t('editor.errEnvLine', { line }));
      env[line.slice(0, eq).trim()] = line.slice(eq + 1).trim();
    }
    return env;
  }

  function buildMcp(errors: Record<string, string>): McpServer[] {
    return servers.map((server, index) => {
      const label = server.name.trim() || `#${index + 1}`;
      if (!server.name.trim()) errors[`mcp-${server.key}-name`] = t('editor.errServerName', { label });
      if (server.mode === 'remote') {
        if (!server.url.trim()) errors[`mcp-${server.key}-url`] = t('editor.errServerUrl', { label });
        return { name: server.name.trim(), args: [], env: {}, url: server.url.trim() };
      }
      if (!server.command.trim()) errors[`mcp-${server.key}-command`] = t('editor.errServerCommand', { label });
      // Editing an unrelated field must preserve existing arguments that contain spaces.
      const previous = seed?.mcp[server.key - 1];
      let env: Record<string, string> = {};
      try {
        env = parseEnv(server.env);
      } catch (cause) {
        errors[`mcp-${server.key}-env`] = cause instanceof Error ? cause.message : String(cause);
      }
      return {
        name: server.name.trim(),
        command: server.command.trim(),
        args: previous && server.args === previous.args.join(' ')
          ? [...previous.args]
          : server.args.trim().split(/\s+/).filter(Boolean),
        env,
        url: null,
      };
    });
  }

  function buildDraft(): { draft: ProfileDraft | null; errors: Record<string, string> } {
    const errors: Record<string, string> = {};
    const trimmedName = originalName ?? (saveAs ? copyName : name).trim();
    if (!trimmedName) errors['profile-name-input'] = t('editor.errName');
    if (providerOn) {
      if (!baseUrl.trim()) errors['provider-base-url'] = t('editor.errBaseUrl');
      if (!apiKeyEnv.trim()) errors['provider-api-key'] = t('editor.errApiKeyEnv');
    }
    const mcp = buildMcp(errors);
    if (Object.keys(errors).length > 0) return { draft: null, errors };
    return {
      draft: {
        originalName,
        name: trimmedName,
        provider: providerOn
          ? { baseUrl: baseUrl.trim(), apiKeyEnv: apiKeyEnv.trim(), model: model.trim() || null }
          : null,
        skills,
        mcp,
      },
      errors,
    };
  }

  function describedBy(id: string, ...base: string[]): string | undefined {
    const ids = [...base];
    if (fieldErrors[id]) ids.push(`${id}-error`);
    return ids.length ? ids.join(' ') : undefined;
  }

  async function focusFirstInvalid(errors: Record<string, string>) {
    await tick();
    const first = Object.keys(errors)[0];
    if (first) document.getElementById(first)?.focus();
  }

  function clearFieldErrors(ids: string[]) {
    if (error) error = null;
    let changed = false;
    const next = { ...fieldErrors };
    for (const id of ids) {
      if (id in next) {
        delete next[id];
        changed = true;
      }
    }
    if (changed) fieldErrors = next;
  }

  function handleFormInput(event: Event) {
    const target = event.target;
    if (target instanceof HTMLElement && target.id) clearFieldErrors([target.id]);
    else if (error) error = null;
  }

  async function handleSubmit(event: SubmitEvent) {
    event.preventDefault();
    if (busy || disabled || (!dirty && originalName)) return;
    addSkill();
    error = null;
    fieldErrors = {};
    const { draft, errors } = buildDraft();
    if (!draft) {
      fieldErrors = errors;
      for (const server of servers) {
        if (!expanded.includes(server.key) && Object.keys(errors).some((id) => id.startsWith(`mcp-${server.key}-`))) {
          expanded.push(server.key);
        }
      }
      const count = Object.keys(errors).length;
      if (count > 1) error = t('editor.fixErrors', { count });
      await focusFirstInvalid(errors);
      return;
    }
    busy = true;
    try {
      const creating = originalName === null;
      let next = await saveProfile(draft);
      if (creating) {
        try {
          next = await bindDirectory(workspace.cwd, draft.name);
        } catch (cause) {
          onsaved(next);
          toast(t('config.bindingFailed', { name: draft.name, error: String(cause) }), 'error');
          return;
        }
      }
      onsaved(next);
      toast(t(creating ? 'config.created' : 'config.saved', { name: draft.name }));
    } catch (cause) {
      error = cause instanceof Error ? cause.message : String(cause);
      await tick();
      errorEl?.focus();
    } finally {
      busy = false;
    }
  }
</script>

{#snippet fieldError(id: string)}
  {#if fieldErrors[id]}
    <p id={`${id}-error`} class="field-error">{fieldErrors[id]}</p>
  {/if}
{/snippet}

<svelte:window onkeydown={saveShortcut} />

<form id="tool-config" bind:this={form} onsubmit={handleSubmit} oninput={handleFormInput} novalidate>
  <fieldset disabled={busy || disabled} class="editor-sections">
    {#if error}
      <div class="form-error" role="alert" tabindex="-1" bind:this={errorEl}>{error}</div>
    {/if}

    {#if originalName === null}
      <div class="field new-profile">
        <div class="flex items-center justify-between gap-2">
          <p class="text-sm text-ink-2">{t(saveAs ? 'config.copyHint' : 'config.newHint')}</p>
        </div>
        <label class="label" for="profile-name-input">{t('editor.nameLabel')}</label>
        <input
          id="profile-name-input"
          class="input"
          value={saveAs ? copyName : name}
          oninput={(event) => {
            if (saveAs) copyName = event.currentTarget.value;
            else name = event.currentTarget.value;
          }}
          placeholder={t('editor.namePlaceholder')}
          autocomplete="off"
          aria-invalid={fieldErrors['profile-name-input'] ? 'true' : undefined}
          aria-describedby={describedBy('profile-name-input')}
        />
        {@render fieldError('profile-name-input')}
      </div>
    {/if}

    <div class="edit-group" role="group" aria-labelledby="provider-group-label">
      <div class="group-line">
        <Icon name="sliders" size={20} />
        <div class="group-title">
          <h3 class="config-heading" id="provider-group-label">{t('editor.provider')}</h3>
          {@render destination('projectSettings', providerOn)}
        </div>
        <label class="switch">
          <input
            type="checkbox"
            bind:checked={providerOn}
            onchange={() => clearFieldErrors(['provider-base-url', 'provider-api-key'])}
          />
          <span class="switch-track" aria-hidden="true"><span class="switch-thumb"></span></span>
          <span>{t('editor.overrideEndpoint')}</span>
        </label>
      </div>
      {#if providerOn}
        <div class="provider-fields">
          <div class="field">
            <label class="sub-label" for="provider-base-url">{t('editor.baseUrl')}</label>
            <input
              id="provider-base-url"
              class="input mono"
              bind:value={baseUrl}
              placeholder="https://api.example.com"
              aria-invalid={fieldErrors['provider-base-url'] ? 'true' : undefined}
              aria-describedby={describedBy('provider-base-url')}
            />
            {@render fieldError('provider-base-url')}
          </div>
          <div class="field">
            <label class="sub-label" for="provider-api-key">{t('editor.apiKeyEnv')}</label>
            <input
              id="provider-api-key"
              class="input mono"
              bind:value={apiKeyEnv}
              placeholder="ANTHROPIC_API_KEY"
              aria-invalid={fieldErrors['provider-api-key'] ? 'true' : undefined}
              aria-describedby={describedBy('provider-api-key', 'provider-api-key-hint')}
            />
            {@render fieldError('provider-api-key')}
          </div>
          <div class="field">
            <label class="sub-label" for="provider-model">{t('editor.model')}</label>
            <input id="provider-model" class="input mono" bind:value={model} placeholder={t('editor.optional')} />
          </div>
          <p id="provider-api-key-hint" class="hint col-span-full flex items-center gap-1.5">
            <Icon name="info" size={14} />
            {t('editor.apiKeyHint')}
          </p>
        </div>
      {:else}
        <p class="hint empty-detail">{t('editor.defaultProviderHint')}</p>
      {/if}
    </div>

    <div class="edit-group" role="group" aria-labelledby="mcp-group-label">
      <div class="group-line">
        <Icon name="server" size={20} />
        <div class="group-title">
          <h3 class="config-heading" id="mcp-group-label">
            {t('editor.mcpServers')} <span class="count">{servers.length}</span>
          </h3>
          {@render destination('projectMcp', servers.length > 0)}
        </div>
        <button type="button" class="btn sm ghost" bind:this={addButton} onclick={addServer}>
          <Icon name="plus" size={15} /> {t('editor.addServer')}
        </button>
      </div>
      {#if servers.length}
        <div class="server-list divide-y divide-line">
          {#each servers as server, index (server.key)}
            {const open = $derived(expanded.includes(server.key))}
            {const invalid = $derived(Object.keys(fieldErrors).some((id) => id.startsWith(`mcp-${server.key}-`)))}
            <div>
              <button
                type="button"
                class="server-row"
                aria-expanded={open}
                aria-controls={`server-${server.key}`}
                onclick={() => expanded = open ? expanded.filter((key) => key !== server.key) : [...expanded, server.key]}
              >
                <span class="text-ink-3"><Icon name={server.mode === 'remote' ? 'globe' : 'terminal'} size={16} /></span>
                <span class="server-name truncate font-medium">{server.name.trim() || t('editor.serverN', { n: index + 1 })}</span>
                <span class="mono min-w-0 flex-1 truncate text-xs text-ink-3 max-[560px]:hidden">
                  {server.mode === 'remote' ? hostOf(server.url) : server.command}
                </span>
                {#if invalid}<span class="text-danger"><Icon name="alert" /></span>{/if}
                <span class="mono rounded-sm bg-surface-2 px-2 py-0.5 text-2xs text-ink-2">{server.mode}</span>
                <span class="disclosure"><Icon name="chevron" size={15} /></span>
              </button>
              <div id={`server-${server.key}`} hidden={!open}>
                <div class="server-editor flex flex-col gap-3">
                  <div class="flex flex-wrap items-end gap-2">
                    <div class="field min-w-[130px] flex-1">
                      <label class="sub-label" for={`mcp-${server.key}-name`}>{t('editor.fieldName')}</label>
                      <input
                        id={`mcp-${server.key}-name`}
                        class="input"
                        placeholder={t('editor.namePlaceholderShort')}
                        bind:value={server.name}
                        aria-invalid={fieldErrors[`mcp-${server.key}-name`] ? 'true' : undefined}
                        aria-describedby={describedBy(`mcp-${server.key}-name`)}
                      />
                      {@render fieldError(`mcp-${server.key}-name`)}
                    </div>
                    <div class="seg transport" role="group" aria-label={t('editor.transportAria', { n: index + 1 })} style="--idx: {server.mode === 'remote' ? 1 : 0}; --count: 2">
                      <span class="seg-thumb"></span>
                      <button
                        type="button"
                        class={{ on: server.mode === 'stdio' }}
                        aria-pressed={server.mode === 'stdio'}
                        onclick={() => changeMode(server, 'stdio')}
                      >
                        stdio
                      </button>
                      <button
                        type="button"
                        class={{ on: server.mode === 'remote' }}
                        aria-pressed={server.mode === 'remote'}
                        onclick={() => changeMode(server, 'remote')}
                      >
                        remote
                      </button>
                    </div>
                    <button
                      type="button"
                      class="icon-btn danger"
                      aria-label={t('editor.removeServerAria', { n: index + 1 })}
                      title={t('editor.removeServer')}
                      onclick={() => (removing = server)}
                    >
                      <Icon name="trash" size={16} />
                    </button>
                  </div>
                  {#if server.mode === 'remote'}
                    <div class="field">
                      <label class="sub-label" for={`mcp-${server.key}-url`}>{t('editor.fieldUrl')}</label>
                      <input
                        id={`mcp-${server.key}-url`}
                        class="input mono"
                        placeholder="https://example.com/mcp"
                        bind:value={server.url}
                        aria-invalid={fieldErrors[`mcp-${server.key}-url`] ? 'true' : undefined}
                        aria-describedby={describedBy(`mcp-${server.key}-url`)}
                      />
                      {@render fieldError(`mcp-${server.key}-url`)}
                    </div>
                  {:else}
                    <div class="grid grid-cols-2 gap-2.5 max-[560px]:grid-cols-1">
                      <div class="field">
                        <label class="sub-label" for={`mcp-${server.key}-command`}>{t('editor.fieldCommand')}</label>
                        <input
                          id={`mcp-${server.key}-command`}
                          class="input mono"
                          placeholder="uvx"
                          bind:value={server.command}
                          aria-invalid={fieldErrors[`mcp-${server.key}-command`] ? 'true' : undefined}
                          aria-describedby={describedBy(`mcp-${server.key}-command`)}
                        />
                        {@render fieldError(`mcp-${server.key}-command`)}
                      </div>
                      <div class="field">
                        <label class="sub-label" for={`mcp-${server.key}-args`}>{t('editor.fieldArgs')}</label>
                        <input
                          id={`mcp-${server.key}-args`}
                          class="input mono"
                          placeholder={t('editor.argsPlaceholder')}
                          bind:value={server.args}
                        />
                      </div>
                    </div>
                    <div class="field">
                      <label class="sub-label" for={`mcp-${server.key}-env`}>{t('editor.fieldEnv')}</label>
                      <textarea
                        id={`mcp-${server.key}-env`}
                        class="input mono min-h-[52px]"
                        placeholder={t('editor.envPlaceholder')}
                        bind:value={server.env}
                        aria-invalid={fieldErrors[`mcp-${server.key}-env`] ? 'true' : undefined}
                        aria-describedby={describedBy(`mcp-${server.key}-env`)}
                      ></textarea>
                      {@render fieldError(`mcp-${server.key}-env`)}
                    </div>
                  {/if}
                </div>
              </div>
            </div>
          {/each}
        </div>
      {:else}
        <p class="hint empty-detail">{t('editor.noServers')}</p>
      {/if}
    </div>

    <div class="edit-group" role="group" aria-labelledby="skills-group-label">
      <div class="group-line">
        <Icon name="spark" size={20} />
        <div class="group-title">
          <h3 class="config-heading" id="skills-group-label">
            {t('editor.skills')} <span class="count">{skills.length}</span>
          </h3>
          {@render destination('projectSkills', skills.length > 0)}
        </div>
      </div>
      <div class="skill-editor">
        <div class="skill-list">
          {#each skills as skill (skill)}
            <span class="skill-item mono">
              <span class="truncate" title={skill}>{skill}</span>
              <button
                type="button"
                class="-mr-1.5 grid size-6 place-items-center rounded-full opacity-65 transition-[opacity,background-color] duration-120 ease-soft hover:bg-surface-2 hover:opacity-100"
                aria-label={t('editor.removeSkillAria', { skill })}
                onclick={() => (skills = skills.filter((item) => item !== skill))}
              >
                <Icon name="x" size={11} />
              </button>
            </span>
          {/each}
          <input
            class="h-[28px] min-w-[120px] flex-1 border-0 bg-transparent text-sm text-ink outline-none placeholder:text-ink-3"
            aria-label={t('editor.addSkillAria')}
            placeholder={skills.length ? t('editor.skillPlaceholderAdd') : t('editor.skillPlaceholderEmpty')}
            bind:value={skillInput}
            onkeydown={onSkillKey}
            onblur={addSkill}
          />
        </div>
        <p class="hint">{t('editor.skillsHint')}</p>
      </div>
    </div>
  </fieldset>
</form>

{#if removing}
  <ConfirmDialog
    title={t('editor.removeServer')}
    message={t('editor.removeConfirm', { name: removing.name || t('editor.serverN', { n: servers.indexOf(removing) + 1 }) })}
    confirmLabel={t('editor.removeServer')}
    danger
    onconfirm={removeServer}
    onclose={() => (removing = null)}
  />
{/if}
