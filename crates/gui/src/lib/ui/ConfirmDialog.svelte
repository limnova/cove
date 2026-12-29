<script lang="ts">
  import Modal from './Modal.svelte';

  let {
    title,
    message,
    detail,
    confirmLabel,
    cancelLabel = 'Cancel',
    busyLabel = 'Working…',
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

<Modal {title} {onclose} size="sm">
  <p class="text-base leading-[1.55] text-ink">{message}</p>
  {#if detail}
    <p class="mt-2 text-sm leading-[1.55] text-ink-2 [overflow-wrap:anywhere]">{detail}</p>
  {/if}

  {#snippet footer()}
    <span class="flex-1"></span>
    <button type="button" class="btn ghost" onclick={onclose} disabled={busy} data-autofocus>
      {cancelLabel}
    </button>
    <button
      type="button"
      class="btn {danger ? 'danger-solid' : 'primary'}"
      onclick={onconfirm}
      disabled={busy}
    >
      {busy ? busyLabel : confirmLabel}
    </button>
  {/snippet}
</Modal>

