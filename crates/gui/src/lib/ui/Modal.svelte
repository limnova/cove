<script lang="ts">
  import { onMount, type Snippet } from 'svelte';
  import { fade, fly } from 'svelte/transition';

  let {
    title,
    subtitle,
    size = 'md',
    onclose,
    children,
    footer,
  }: {
    title: string;
    subtitle?: string;
    size?: 'sm' | 'md';
    onclose: () => void;
    children: Snippet;
    footer?: Snippet;
  } = $props();

  const titleId = $props.id();
  const FOCUSABLE =
    'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

  let panel = $state<HTMLDivElement | null>(null);
  let body = $state<HTMLDivElement | null>(null);

  function focusable(): HTMLElement[] {
    if (!panel) return [];
    return Array.from(panel.querySelectorAll<HTMLElement>(FOCUSABLE)).filter(
      (element) => element.getClientRects().length > 0,
    );
  }

  onMount(() => {
    const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    const target =
      panel?.querySelector<HTMLElement>('[data-autofocus]') ??
      body?.querySelector<HTMLElement>(FOCUSABLE) ??
      panel;
    target?.focus({ preventScroll: true });

    return () => {
      if (previous?.isConnected) previous.focus({ preventScroll: true });
    };
  });

  function handleKey(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      onclose();
      return;
    }
    if (event.key !== 'Tab') return;

    const nodes = focusable();
    if (nodes.length === 0) {
      event.preventDefault();
      panel?.focus();
      return;
    }

    const first = nodes[0];
    const last = nodes[nodes.length - 1];
    const active = document.activeElement;

    if (!panel?.contains(active)) {
      // Focus was reset (e.g. content swapped or clicked on non-focusable chrome);
      // pull it back inside instead of letting Tab escape to the page behind.
      event.preventDefault();
      (event.shiftKey ? last : first).focus();
      return;
    }

    if (event.shiftKey && (active === first || active === panel)) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && active === last) {
      event.preventDefault();
      first.focus();
    }
  }
</script>

<svelte:window onkeydown={handleKey} />

<div
  class="fixed inset-0 z-50 grid place-items-center bg-scrim p-6 backdrop-blur-[2px]"
  role="presentation"
  onmousedown={(event) => {
    if (event.target === event.currentTarget) onclose();
  }}
  transition:fade={{ duration: 160 }}
>
  <div
    class="card {size === 'sm' ? 'w-[min(440px,100%)]' : 'w-[min(620px,100%)]'} flex max-h-[calc(100vh-64px)] flex-col overflow-hidden border border-line bg-bg shadow-pop focus:outline-none"
    bind:this={panel}
    role="dialog"
    aria-modal="true"
    aria-labelledby={titleId}
    tabindex="-1"
    transition:fly={{ y: 10, duration: 230 }}
  >
    <header class="flex items-start justify-between gap-4 border-b border-line bg-surface px-[22px] pt-[18px] pb-3.5">
      <div class="min-w-0">
        <h2 id={titleId} class="text-xl tracking-[-0.03em]">{title}</h2>
        {#if subtitle}
          <p class="mt-1 text-sm text-ink-2">{subtitle}</p>
        {/if}
      </div>
      <button type="button" class="-mr-1 grid size-7 flex-none place-items-center rounded-sm text-ink-2 transition-colors duration-120 ease-soft hover:bg-surface-2 hover:text-ink" onclick={onclose} aria-label="Close">
        <svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true">
          <path d="m3 3 8 8m0-8-8 8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" />
        </svg>
      </button>
    </header>
    <div class="min-h-0 flex-1 overflow-y-auto px-[22px] pt-[18px] pb-[22px]" bind:this={body}>
      {@render children()}
    </div>
    {#if footer}
      <footer class="flex items-center gap-2 border-t border-line bg-surface px-[22px] py-3.5">
        {@render footer()}
      </footer>
    {/if}
  </div>
</div>

