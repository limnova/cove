<script lang="ts">
  import { fly } from 'svelte/transition';
  import Icon from './Icon.svelte';
  import { dismiss, toasts } from '../toast.svelte';

  const icons = { success: 'check', info: 'info', error: 'alert' } as const;
</script>

<div class="toasts" role="status" aria-live="polite">
  {#each toasts as item (item.id)}
    <div class="toast {item.tone}" in:fly={{ y: 8, duration: 200 }} out:fly={{ y: 6, duration: 140 }}>
      <Icon name={icons[item.tone]} size={15} />
      <span>{item.message}</span>
      <button
        type="button"
        class="icon-btn"
        aria-label="Dismiss notification"
        onclick={() => dismiss(item.id)}
      >
        <Icon name="x" size={12} />
      </button>
    </div>
  {/each}
</div>
