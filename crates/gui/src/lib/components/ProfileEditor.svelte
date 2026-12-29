<script lang="ts">
  import { tick, untrack } from 'svelte';
  import Modal from '../ui/Modal.svelte';
  import Icon from '../ui/Icon.svelte';
  import { deleteProfile, saveProfile, type ProfileDraft } from '../actions';
  import { toast } from '../toast.svelte';
  import { t, tp } from '../i18n.svelte';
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
  let fieldErrors = $state<Record<string, string>>({});
  let errorEl = $state<HTMLDivElement | null>(null);
  let busy = $state(false);
  let confirm = $state<ConfirmKind | null>(null);
  let confirmReturnFocus: HTMLElement | null = null;

  function snapshot(): string {
    return JSON.stringify({
      name,
      provider: providerOn ? { baseUrl, apiKeyEnv, model } : null,
      servers: servers.map(({ key: _key, ...rest }) => rest),
      skills,
    });
  }

  const initialSnapshot = untrack(snapshot);
  let dirty = $derived(snapshot() !== initialSnapshot);

  // Dialog chrome reflects the pending confirmation so the title always matches the content.
  const modalTitle = $derived(
    confirm === 'delete'
      ? t('editor.deleteTitle')
      : confirm === 'discard'
        ? t('editor.discardTitle')
        : isEdit
          ? t('editor.editTitle')
          : t('editor.newTitle'),
  );
  const modalSubtitle = $derived(
    confirm ? undefined : isEdit ? t('editor.editSubtitle') : t('editor.newSubtitle'),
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
      let env: Record<string, string> = {};
      try {
        env = parseEnv(server.env);
      } catch (cause) {
        errors[`mcp-${server.key}-env`] = cause instanceof Error ? cause.message : String(cause);
      }
      return {
        name: server.name.trim(),
        command: server.command.trim(),
        args: server.args.trim().split(/\s+/).filter(Boolean),
        env,
        url: null,
      };
    });
  }

  function buildDraft(): { draft: ProfileDraft | null; errors: Record<string, string> } {
    const errors: Record<string, string> = {};
    const trimmedName = name.trim();
    if (!trimmedName) errors['profile-name-input'] = t('editor.errName');
    if (providerOn) {
      if (!baseUrl.trim()) errors['provider-base-url'] = t('editor.errBaseUrl');
      if (!apiKeyEnv.trim()) errors['provider-api-key'] = t('editor.errApiKeyEnv');
    }
    const mcp = buildMcp(errors);
    if (Object.keys(errors).length > 0) return { draft: null, errors };
    return {
      draft: {
        originalName: seed?.name ?? null,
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
    if (busy) return;
    error = null;
    fieldErrors = {};
    const { draft, errors } = buildDraft();
    if (!draft) {
      fieldErrors = errors;
      const count = Object.keys(errors).length;
      if (count > 1) error = t('editor.fixErrors', { count });
      await focusFirstInvalid(errors);
      return;
    }
    busy = true;
    try {
      const next = await saveProfile(draft);
      onsaved(next, draft.name);
    } catch (cause) {
      await showError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      busy = false;
    }
  }

  async function handleDelete() {
    if (!seed || busy) return;
    error = null;
    fieldErrors = {};
    busy = true;
    try {
      const next = await deleteProfile(seed.name);
      toast(t('editor.deleted', { name: seed.name }));
      onsaved(next, '');
    } catch (cause) {
      confirm = null;
      await showError(cause instanceof Error ? cause.message : String(cause));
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

<Modal title={modalTitle} subtitle={modalSubtitle} {busy} onclose={requestClose}>
  {#if confirm === 'delete'}
    <div class="flex flex-col gap-2 py-1">
      <p class="text-base font-medium text-ink">{t('editor.deleteLead', { name: seed?.name ?? '' })}</p>
      {#if boundPaths.length}
        <p class="muted text-sm leading-[1.55]">
          {tp('editor.boundWarning', boundPaths.length)}
        </p>
        <ul class="m-0 mt-0.5 flex list-none flex-col gap-1 p-0 text-xs text-ink-2">
          {#each boundPaths as path (path)}
            <li class="mono">{path}</li>
          {/each}
        </ul>
      {:else}
        <p class="muted text-sm leading-[1.55]">
          {t('editor.deleteDetail')}
        </p>
      {/if}
    </div>
  {:else if confirm === 'discard'}
    <div class="flex flex-col gap-2 py-1">
      <p class="text-base font-medium text-ink">{t('editor.discardLead', { name: name.trim() || t('editor.thisProfile') })}</p>
      <p class="muted text-sm leading-[1.55]">{t('editor.discardDetail')}</p>
    </div>
  {:else}
    <form
      id="profile-form"
      class="flex flex-col gap-4.5"
      onsubmit={handleSubmit}
      oninput={handleFormInput}
    >
      {#if error}
        <div class="form-error" role="alert" tabindex="-1" bind:this={errorEl}>{error}</div>
      {/if}

      <div class="field">
        <label class="label" for="profile-name-input">{t('editor.nameLabel')}</label>
        <input
          id="profile-name-input"
          class="input"
          bind:value={name}
          placeholder={t('editor.namePlaceholder')}
          autocomplete="off"
          aria-invalid={fieldErrors['profile-name-input'] ? 'true' : undefined}
          aria-describedby={describedBy('profile-name-input')}
          data-autofocus
        />
        {@render fieldError('profile-name-input')}
      </div>

      <div class="flex min-w-0 flex-col gap-2.5 border-t border-line pt-4" role="group" aria-labelledby="provider-group-label">
        <div class="mb-0.5 flex items-center justify-between gap-3">
          <span class="label" id="provider-group-label">{t('editor.provider')}</span>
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
          <div class="grid grid-cols-2 gap-2.5 max-[560px]:grid-cols-1">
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
            <div class="field col-span-full">
              <label class="sub-label" for="provider-model">{t('editor.model')}</label>
              <input id="provider-model" class="input mono" bind:value={model} placeholder={t('editor.optional')} />
            </div>
            <p id="provider-api-key-hint" class="hint col-span-full">
              {t('editor.apiKeyHint')}
            </p>
          </div>
        {:else}
          <p class="hint">{t('editor.defaultProviderHint')}</p>
        {/if}
      </div>

      <div class="flex min-w-0 flex-col gap-2.5 border-t border-line pt-4" role="group" aria-labelledby="mcp-group-label">
        <div class="mb-0.5 flex items-center justify-between gap-3">
          <span class="label" id="mcp-group-label">{t('editor.mcpServers')}</span>
          <span class="font-mono text-2xs text-ink-3">{servers.length}</span>
        </div>
        {#each servers as server, index (server.key)}
          <div class="flex flex-col gap-2.5 rounded-md border border-line bg-surface p-3">
            <div class="flex items-center gap-2">
              <span class="flex-1 text-xs font-semibold text-ink-2">{t('editor.serverN', { n: index + 1 })}</span>
              <div class="seg transport" role="group" aria-label={t('editor.transportAria', { n: index + 1 })} style="--idx: {server.mode === 'remote' ? 1 : 0}; --count: 2">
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
                aria-label={t('editor.removeServerAria', { n: index + 1 })}
                title={t('editor.removeServer')}
                onclick={() => removeServer(server.key)}
              >
                <Icon name="x" size={14} />
              </button>
            </div>
            <div class="field">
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
        {/each}
        <button type="button" class="btn ghost sm self-start" onclick={addServer}>
          <Icon name="plus" size={13} /> {t('editor.addServer')}
        </button>
      </div>

      <div class="flex min-w-0 flex-col gap-2.5 border-t border-line pt-4" role="group" aria-labelledby="skills-group-label">
        <div class="mb-0.5 flex items-center justify-between gap-3">
          <span class="label" id="skills-group-label">{t('editor.skills')}</span>
          <span class="font-mono text-2xs text-ink-3">{skills.length}</span>
        </div>
        <div class="flex flex-wrap items-center gap-1.5 rounded-sm border border-control-line bg-surface px-2 py-1.5 transition-[border-color,box-shadow] duration-120 ease-soft focus-within:border-accent focus-within:ring-[3px] focus-within:ring-accent-soft">
          {#each skills as skill (skill)}
            <span class="pill mono">
              {skill}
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
            class="h-[26px] min-w-[150px] flex-1 border-0 bg-transparent text-sm text-ink outline-none placeholder:text-ink-3"
            aria-label={t('editor.addSkillAria')}
            placeholder={skills.length ? t('editor.skillPlaceholderAdd') : t('editor.skillPlaceholderEmpty')}
            bind:value={skillInput}
            onkeydown={onSkillKey}
            onblur={addSkill}
          />
        </div>
        <p class="hint">{t('editor.skillsHint')}</p>
      </div>
    </form>
  {/if}

  {#snippet footer()}
    {#if confirm === 'delete'}
      <span class="flex-1"></span>
      <button type="button" id="confirm-cancel" class="btn ghost" onclick={cancelConfirm} disabled={busy}>
        {t('editor.keepProfile')}
      </button>
      <button
        type="button"
        class="btn danger-solid"
        onclick={handleDelete}
        disabled={busy || boundPaths.length > 0}
        aria-busy={busy ? 'true' : undefined}
        title={boundPaths.length ? t('editor.unbindFirst') : undefined}
      >
        {busy ? t('editor.deleting') : t('editor.delete')}
      </button>
    {:else if confirm === 'discard'}
      <span class="flex-1"></span>
      <button type="button" id="confirm-cancel" class="btn ghost" onclick={cancelConfirm}>
        {t('editor.keepEditing')}
      </button>
      <button type="button" class="btn danger-solid" onclick={onclose}>{t('editor.discard')}</button>
    {:else}
      {#if isEdit}
        <button type="button" class="btn danger" onclick={() => openConfirm('delete')} disabled={busy}>
          <Icon name="trash" size={13} /> {t('editor.delete')}
        </button>
      {/if}
      <span class="flex-1"></span>
      <button type="button" class="btn ghost" onclick={requestClose} disabled={busy}>{t('common.cancel')}</button>
      <button type="submit" form="profile-form" class="btn primary" disabled={busy} aria-busy={busy ? 'true' : undefined}>
        {busy ? t('editor.saving') : isEdit ? t('editor.save') : t('editor.create')}
      </button>
    {/if}
  {/snippet}
</Modal>

