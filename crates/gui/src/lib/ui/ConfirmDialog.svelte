<script lang="ts">
  import Modal from './Modal.svelte';
  import { t } from '../i18n.svelte';

  let {
    title,
    message,
    detail,
    confirmLabel,
    cancelLabel,
    busyLabel,
    danger = false,
    busy = false,
    onconfirm,
    onclose,
  }: {
    title: string;
    message: string;
    detail?: string;
    confirmLabel: string;
    cancelLabel?: string;
    busyLabel?: string;
    danger?: boolean;
    busy?: boolean;
    onconfirm: () => void;
    onclose: () => void;
  } = $props();
</script>

<Modal {title} {onclose} {busy} size="sm">
  <p class="text-base leading-[1.55] text-ink">{message}</p>
  {#if detail}
    <p class="mt-2 text-sm leading-[1.55] text-ink-2 [overflow-wrap:anywhere]">{detail}</p>
  {/if}

  {#snippet footer()}
    <span class="flex-1"></span>
    <button type="button" class="btn ghost" onclick={onclose} disabled={busy} data-autofocus>
      {cancelLabel ?? t('common.cancel')}
    </button>
    <button
      type="button"
      class="btn {danger ? 'danger-solid' : 'primary'}"
      onclick={onconfirm}
      disabled={busy}
      aria-busy={busy ? 'true' : undefined}
    >
      {busy ? (busyLabel ?? t('common.working')) : confirmLabel}
    </button>
  {/snippet}
</Modal>

