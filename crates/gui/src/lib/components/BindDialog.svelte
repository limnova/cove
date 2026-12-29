<script lang="ts">
  import { untrack } from 'svelte';
  import Modal from '../ui/Modal.svelte';
  import { bindDirectory } from '../actions';
  import { toast } from '../toast.svelte';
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
    const trimmed = path.trim();
    if (!trimmed) {
      error = 'Directory path is required.';
      return;
    }
    busy = true;
    try {
      const next = await bindDirectory(trimmed, profile);
      toast(`Bound directory to profile “${profile}”`);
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
    <form id="bind-form" class="flex flex-col gap-4" onsubmit={handleSubmit}>
      {#if error}
        <div class="form-error" role="alert">{error}</div>
      {/if}
      <label class="field">
        <span class="label">Directory</span>
        <input
          class="input mono"
          bind:value={path}
          placeholder="D:\work\project"
          autocomplete="off"
          data-autofocus
        />
        <span class="hint">Absolute path. A deeper binding takes precedence over its parent.</span>
      </label>
      <label class="field">
        <span class="label">Profile</span>
        <select class="input" bind:value={profile}>
          {#each profiles as item (item.name)}
            <option value={item.name}>{item.name}</option>
          {/each}
        </select>
      </label>
    </form>
  {:else}
    <p class="muted text-sm">Create a profile first, then bind a directory to it.</p>
  {/if}

  {#snippet footer()}
    <span class="flex-1"></span>
    <button type="button" class="btn ghost" onclick={onclose}>Cancel</button>
    {#if profiles.length}
      <button type="submit" form="bind-form" class="btn primary" disabled={busy}>
        {busy ? 'Binding…' : 'Bind directory'}
      </button>
    {/if}
  {/snippet}
</Modal>

