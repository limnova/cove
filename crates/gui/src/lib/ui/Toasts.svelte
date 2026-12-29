<script lang="ts">
  import { fly } from 'svelte/transition';
  import Icon from './Icon.svelte';
  import { dismiss, holdToast, toasts } from '../toast.svelte';
  import { motionMs } from '../motion';
  import { t } from '../i18n.svelte';

  const icons = { success: 'check', info: 'info', error: 'alert' } as const;
</script>

<div class="toasts" role="status" aria-live="polite">
  {#each toasts as item (item.id)}
    <div
      class="toast {item.tone}"
      role="group"
      in:fly={{ y: 8, duration: motionMs(200) }}
      out:fly={{ y: 6, duration: motionMs(140) }}
      onmouseenter={() => holdToast(item.id, 'hover', true)}
      onmouseleave={() => holdToast(item.id, 'hover', false)}
      onfocusin={() => holdToast(item.id, 'focus', true)}
      onfocusout={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget as Node | null)) {
          holdToast(item.id, 'focus', false);
        }
      }}
    >
      <Icon name={icons[item.tone]} size={15} />
      <span>{item.message}</span>
      <button
        type="button"
        class="icon-btn"
        aria-label={t('common.dismiss')}
        onclick={() => dismiss(item.id)}
      >
        <Icon name="x" size={12} />
      </button>
    </div>
  {/each}
</div>
