<script lang="ts">
  import { onMount } from 'svelte';
  import type { Window } from '@tauri-apps/api/window';
  import { t } from '../i18n.svelte';

  let { title }: { title: string } = $props();

  let maximized = $state(false);
  let desktop = $state(false);
  let unlisten: (() => void) | undefined;

  onMount(() => {
    if (!window.__TAURI_INTERNALS__) return;
    desktop = true;

    (async () => {
      const { getCurrentWindow } = await import('@tauri-apps/api/window');
      const win = getCurrentWindow();
      maximized = await win.isMaximized();
      unlisten = await win.onResized(async () => {
        maximized = await win.isMaximized();
      });
    })();

    return () => unlisten?.();
  });

  async function withWindow(action: (win: Window) => Promise<void>) {
    if (!desktop) return;
    const { getCurrentWindow } = await import('@tauri-apps/api/window');
    await action(getCurrentWindow());
  }
</script>

<header class="flex h-[38px] flex-none items-center justify-between border-b border-line bg-surface select-none" data-tauri-drag-region>
  <div class="flex h-full items-center gap-2 px-3.5 text-accent" data-tauri-drag-region>
    <svg class="mark" width="16" height="16" viewBox="0 0 26 26" fill="none" aria-hidden="true" data-tauri-drag-region>
      <path
        d="M3 15.5c2.5 0 2.5-4 5-4s2.5 4 5 4 2.5-4 5-4 2.5 4 5 4"
        stroke="currentColor"
        stroke-width="2.4"
        stroke-linecap="round"
      />
    </svg>
    <span class="font-sans text-xs font-semibold tracking-[0.01em] text-ink-2" data-tauri-drag-region>{title}</span>
  </div>

  {#if desktop}
    <div class="flex h-full">
      <button class="grid h-full w-11 place-items-center text-ink-2 transition-colors duration-120 ease-soft hover:bg-surface-2 hover:text-ink active:bg-line" aria-label={t('titlebar.minimize')} onclick={() => withWindow((win) => win.minimize())}>
        <svg width="11" height="11" viewBox="0 0 11 11" aria-hidden="true">
          <path d="M1 5.5h9" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" />
        </svg>
      </button>
      <button
        class="grid h-full w-11 place-items-center text-ink-2 transition-colors duration-120 ease-soft hover:bg-surface-2 hover:text-ink active:bg-line"
        aria-label={maximized ? t('titlebar.restore') : t('titlebar.maximize')}
        onclick={() => withWindow((win) => win.toggleMaximize())}
      >
        {#if maximized}
          <svg width="11" height="11" viewBox="0 0 11 11" fill="none" aria-hidden="true">
            <rect x="1" y="3" width="7" height="7" rx="1" stroke="currentColor" stroke-width="1.1" />
            <path d="M3.5 3V2a1 1 0 0 1 1-1H9a1 1 0 0 1 1 1v4.5a1 1 0 0 1-1 1h-1" stroke="currentColor" stroke-width="1.1" />
          </svg>
        {:else}
          <svg width="11" height="11" viewBox="0 0 11 11" fill="none" aria-hidden="true">
            <rect x="1" y="1" width="9" height="9" rx="1.2" stroke="currentColor" stroke-width="1.1" />
          </svg>
        {/if}
      </button>
      <button class="grid h-full w-11 place-items-center text-ink-2 transition-colors duration-120 ease-soft hover:bg-danger hover:text-on-danger active:bg-danger active:text-on-danger active:brightness-90" aria-label={t('titlebar.close')} onclick={() => withWindow((win) => win.close())}>
        <svg width="11" height="11" viewBox="0 0 11 11" aria-hidden="true">
          <path d="m1.5 1.5 8 8m0-8-8 8" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" />
        </svg>
      </button>
    </div>
  {/if}
</header>

