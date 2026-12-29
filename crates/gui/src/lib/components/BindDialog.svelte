<script lang="ts">
  import { tick, untrack } from 'svelte';
  import Modal from '../ui/Modal.svelte';
  import { bindDirectory } from '../actions';
  import { toast } from '../toast.svelte';
  import { t } from '../i18n.svelte';
  import type { AppState, Profile } from '../types';

  let {
    defaultPath,
    profiles,
    onclose,
    onsaved,
  }: {
    defaultPath: string;
    profiles: Profile[];
    onclose: () => void;
    onsaved: (next: AppState) => void;
  } = $props();

  const initialPath = untrack(() => defaultPath);
  const initialProfile = untrack(() => profiles[0]?.name ?? '');
  let path = $state(initialPath);
  let profile = $state(initialProfile);
  let error = $state<string | null>(null);
  let pathError = $state<string | null>(null);
  let errorEl = $state<HTMLDivElement | null>(null);
  let pathInput = $state<HTMLInputElement | null>(null);
  let busy = $state(false);
  let confirmDiscard = $state(false);
  let confirmReturnFocus: HTMLElement | null = null;
  let dirty = $derived(path !== initialPath || profile !== initialProfile);

  function clearError() {
    if (pathError) pathError = null;
    if (error) error = null;
  }

  async function openDiscard() {
    confirmReturnFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    confirmDiscard = true;
    await tick();
    document.getElementById('bind-keep-editing')?.focus();
  }

  async function cancelDiscard() {
    confirmDiscard = false;
    await tick();
    const target =
      confirmReturnFocus?.isConnected && confirmReturnFocus !== document.body ? confirmReturnFocus : pathInput;
    target?.focus();
  }

  function requestClose() {
    if (busy) return;
    if (confirmDiscard) {
      void cancelDiscard();
      return;
    }
    if (dirty) {
      void openDiscard();
      return;
    }
    onclose();
  }

  async function handleSubmit(event: SubmitEvent) {
    event.preventDefault();
    if (busy) return;
    error = null;
    pathError = null;
    const trimmed = path.trim();
    if (!trimmed) {
      pathError = t('bind.errorRequired');
      await tick();
      pathInput?.focus();
      return;
    }
    busy = true;
    try {
      const next = await bindDirectory(trimmed, profile);
      toast(t('bind.success', { profile }));
      onsaved(next);
    } catch (cause) {
      error = cause instanceof Error ? cause.message : String(cause);
      await tick();
      errorEl?.focus();
    } finally {
      busy = false;
    }
  }
</script>

<Modal
  title={confirmDiscard ? t('bind.discardTitle') : t('bind.title')}
  subtitle={confirmDiscard ? undefined : t('bind.subtitle')}
  {busy}
  onclose={requestClose}
>
  {#if confirmDiscard}
    <p class="text-base leading-[1.55] text-ink">{t('bind.discardLead')}</p>
  {:else if profiles.length}
    <form id="bind-form" class="flex flex-col gap-4" onsubmit={handleSubmit} oninput={clearError}>
      {#if error}
        <div class="form-error" role="alert" tabindex="-1" bind:this={errorEl}>{error}</div>
      {/if}
      <div class="field">
        <label class="label" for="bind-directory-input">{t('bind.directory')}</label>
        <input
          id="bind-directory-input"
          class="input mono"
          bind:value={path}
          bind:this={pathInput}
          placeholder={t('bind.directoryPlaceholder')}
          autocomplete="off"
          aria-invalid={pathError ? 'true' : undefined}
          aria-describedby={pathError ? 'bind-directory-hint bind-directory-error' : 'bind-directory-hint'}
          data-autofocus
        />
        {#if pathError}
          <p id="bind-directory-error" class="field-error">{pathError}</p>
        {/if}
        <span id="bind-directory-hint" class="hint">{t('bind.directoryHint')}</span>
      </div>
      <div class="field">
        <label class="label" for="bind-profile-select">{t('bind.profile')}</label>
        <select id="bind-profile-select" class="input" bind:value={profile}>
          {#each profiles as item (item.name)}
            <option value={item.name}>{item.name}</option>
          {/each}
        </select>
      </div>
    </form>
  {:else}
    <p class="muted text-sm">{t('bind.empty')}</p>
  {/if}

  {#snippet footer()}
    {#if confirmDiscard}
      <span class="flex-1"></span>
      <button type="button" id="bind-keep-editing" class="btn ghost" onclick={() => void cancelDiscard()}>
        {t('bind.keepEditing')}
      </button>
      <button type="button" class="btn danger-solid" onclick={onclose}>{t('bind.discard')}</button>
    {:else}
      <span class="flex-1"></span>
      <button type="button" class="btn ghost" onclick={requestClose} disabled={busy}>{t('common.cancel')}</button>
      {#if profiles.length}
        <button type="submit" form="bind-form" class="btn primary" disabled={busy} aria-busy={busy ? 'true' : undefined}>
          {busy ? t('bind.binding') : t('bind.submit')}
        </button>
      {/if}
    {/if}
  {/snippet}
</Modal>
