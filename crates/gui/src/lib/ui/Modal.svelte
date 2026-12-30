<script module lang="ts">
  let openModals = 0;

  function setModalOpen(open: boolean) {
    openModals = Math.max(0, openModals + (open ? 1 : -1));
    if (openModals > 0) document.documentElement.dataset.modalOpen = 'true';
    else delete document.documentElement.dataset.modalOpen;
  }
</script>

<script lang="ts">
  import { onMount, type Snippet } from 'svelte';
  import { fade, fly } from 'svelte/transition';
  import { t } from '../i18n.svelte';
  import { motionMs } from '../motion';

  let {
    title,
    subtitle,
    size = 'md',
    busy = false,
    onclose,
    focusOnClose,
    children,
    footer,
  }: {
    title: string;
    subtitle?: string;
    size?: 'sm' | 'md' | 'lg';
    busy?: boolean;
    onclose: () => void;
    focusOnClose?: () => HTMLElement | null;
    children: Snippet;
    footer?: Snippet;
  } = $props();

  const titleId = $props.id();
  const FOCUSABLE =
    'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

  let overlay = $state<HTMLDivElement | null>(null);
  let panel = $state<HTMLDivElement | null>(null);
  let body = $state<HTMLDivElement | null>(null);

  function focusable(): HTMLElement[] {
    if (!panel) return [];
    return Array.from(panel.querySelectorAll<HTMLElement>(FOCUSABLE)).filter(
      (element) => element.getClientRects().length > 0,
    );
  }

  /**
   * Mark every sibling along the ancestor chain inert so the dialog is the only
   * reachable subtree. Toasts stay live for announcements; CSS disables their pointer events.
   */
  function isolateBackground(root: HTMLElement): () => void {
    const inerted: HTMLElement[] = [];
    let node: HTMLElement = root;
    while (node.parentElement && node.parentElement !== document.body) {
      const parent: HTMLElement = node.parentElement;
      for (const child of Array.from(parent.children)) {
        if (child === node || !(child instanceof HTMLElement)) continue;
        if (child.matches('.toasts') || child.inert) continue;
        child.inert = true;
        inerted.push(child);
      }
      node = parent;
    }
    return () => {
      for (const element of inerted) element.inert = false;
    };
  }

  onMount(() => {
    const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    const releaseInert = overlay ? isolateBackground(overlay) : () => {};
    setModalOpen(true);

    const target =
      panel?.querySelector<HTMLElement>('[data-autofocus]') ??
      body?.querySelector<HTMLElement>(FOCUSABLE) ??
      panel;
    target?.focus({ preventScroll: true });

    return () => {
      releaseInert();
      setModalOpen(false);
      const destination = focusOnClose?.() ?? previous;
      if (destination?.isConnected) destination.focus({ preventScroll: destination === previous });
    };
  });

  function handleKey(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      if (!busy) onclose();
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
  class="fixed inset-0 z-50 grid grid-cols-1 place-items-center bg-scrim p-6 backdrop-blur-[2px] max-[480px]:p-3"
  role="presentation"
  bind:this={overlay}
  onmousedown={(event) => {
    if (event.target === event.currentTarget && !busy) onclose();
  }}
  transition:fade={{ duration: motionMs(160) }}
>
  <div
    class="card {size === 'sm' ? 'w-[min(440px,100%)]' : size === 'lg' ? 'w-[min(560px,100%)]' : 'w-[min(620px,100%)]'} flex max-h-[calc(100vh-64px)] min-w-0 flex-col overflow-hidden [overflow-wrap:anywhere] border border-line bg-bg shadow-pop focus:outline-none"
    bind:this={panel}
    role="dialog"
    aria-modal="true"
    aria-labelledby={titleId}
    aria-busy={busy ? 'true' : undefined}
    tabindex="-1"
    transition:fly={{ y: 10, duration: motionMs(230) }}
  >
    <header class="flex items-start justify-between gap-4 border-b border-line bg-surface px-[22px] pt-[18px] pb-3.5">
      <div class="min-w-0">
        <h2 id={titleId} class="text-xl tracking-[-0.03em]">{title}</h2>
        {#if subtitle}
          <p class="mt-1 text-sm text-ink-2">{subtitle}</p>
        {/if}
      </div>
      <button
        type="button"
        class="-mr-1 grid size-7 flex-none place-items-center rounded-sm text-ink-2 transition-colors duration-120 ease-soft hover:bg-surface-2 hover:text-ink"
        onclick={onclose}
        disabled={busy}
        aria-label={t('common.close')}
      >
        <svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true">
          <path d="m3 3 8 8m0-8-8 8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" />
        </svg>
      </button>
    </header>
    <div class="min-h-0 flex-1 overflow-y-auto px-[22px] pt-[18px] pb-[22px]" bind:this={body}>
      {@render children()}
    </div>
    {#if footer}
      <footer class="flex flex-wrap items-center justify-end gap-2 border-t border-line bg-surface px-[22px] py-3.5 max-[440px]:px-3">
        {@render footer()}
      </footer>
    {/if}
  </div>
</div>
