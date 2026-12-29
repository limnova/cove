<script lang="ts">
  import { untrack } from 'svelte';
  import Modal from '../ui/Modal.svelte';
  import { bindDirectory } from '../actions';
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

  let path = $state(untrack(() => defaultPath));
  let profile = $state(untrack(() => profiles[0]?.name ?? ''));
  let error = $state<string | null>(null);
  let busy = $state(false);

  async function handleSubmit(event: SubmitEvent) {
    event.preventDefault();
    error = null;
    if (!path.trim()) {
      error = 'Directory path is required.';
      return;
    }
    busy = true;
    try {
      const next = await bindDirectory(path.trim(), profile);
      onsaved(next);
    } catch (cause) {
      error = cause instanceof Error ? cause.message : String(cause);
    } finally {
      busy = false;
    }
  }
</script>

<Modal title="Bind directory" subtitle="The deepest matching directory wins." {onclose}>
  {#if profiles.length}
    <form class="form" onsubmit={handleSubmit}>
      {#if error}
        <div class="form-error" role="alert">{error}</div>
      {/if}
      <label class="field">
        <span class="label">Directory</span>
        <input class="input mono" bind:value={path} placeholder="D:\work\project" autocomplete="off" />
      </label>
      <label class="field">
        <span class="label">Profile</span>
        <select class="input" bind:value={profile}>
          {#each profiles as item (item.name)}
            <option value={item.name}>{item.name}</option>
          {/each}
        </select>
      </label>
      <footer class="actions">
        <button type="button" class="btn ghost" onclick={onclose}>Cancel</button>
        <button type="submit" class="btn primary" disabled={busy}>
          {busy ? 'Binding…' : 'Bind directory'}
        </button>
      </footer>
    </form>
  {:else}
    <p class="none muted">Create a profile first, then bind a directory to it.</p>
    <footer class="actions">
      <button type="button" class="btn ghost" onclick={onclose}>Close</button>
    </footer>
  {/if}
</Modal>

<style>
  .form {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .label {
    font-size: var(--text-xs);
    font-weight: 600;
    letter-spacing: 0.02em;
    color: var(--c-ink-2);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding-top: 14px;
    border-top: 1px solid var(--c-line);
  }

  .none {
    font-size: var(--text-sm);
    margin-bottom: 16px;
  }
</style>
