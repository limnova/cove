<script lang="ts">
  import { onMount } from 'svelte';
  import type { Window } from '@tauri-apps/api/window';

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

<header class="titlebar" data-tauri-drag-region>
  <div class="title-left" data-tauri-drag-region>
    <svg class="mark" width="16" height="16" viewBox="0 0 26 26" fill="none" aria-hidden="true" data-tauri-drag-region>
      <path
        d="M3 15.5c2.5 0 2.5-4 5-4s2.5 4 5 4 2.5-4 5-4 2.5 4 5 4"
        stroke="currentColor"
        stroke-width="2.4"
        stroke-linecap="round"
      />
    </svg>
    <span class="title-name" data-tauri-drag-region>Cove</span>
  </div>

  {#if desktop}
    <div class="controls">
      <button class="ctl" aria-label="Minimize" onclick={() => withWindow((win) => win.minimize())}>
        <svg width="11" height="11" viewBox="0 0 11 11" aria-hidden="true">
          <path d="M1 5.5h9" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" />
        </svg>
      </button>
      <button
        class="ctl"
        aria-label={maximized ? 'Restore' : 'Maximize'}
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
      <button class="ctl close" aria-label="Close" onclick={() => withWindow((win) => win.close())}>
        <svg width="11" height="11" viewBox="0 0 11 11" aria-hidden="true">
          <path d="m1.5 1.5 8 8m0-8-8 8" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" />
        </svg>
      </button>
    </div>
  {/if}
</header>

<style>
  .titlebar {
    flex: none;
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 38px;
    background: var(--c-surface);
    border-bottom: 1px solid var(--c-line);
    user-select: none;
    -webkit-user-select: none;
  }

  .title-left {
    display: flex;
    align-items: center;
    gap: 7px;
    height: 100%;
    padding: 0 14px;
    color: var(--c-accent);
  }

  .title-name {
    font-family: var(--font-sans);
    font-size: var(--text-xs);
    font-weight: 600;
    letter-spacing: 0.01em;
    color: var(--c-ink-2);
  }

  .controls {
    display: flex;
    height: 100%;
  }

  .ctl {
    display: grid;
    place-items: center;
    width: 44px;
    height: 100%;
    color: var(--c-ink-2);
    transition:
      background-color var(--t-fast) var(--e-out),
      color var(--t-fast) var(--e-out);
  }

  .ctl:hover {
    background: var(--c-surface-2);
    color: var(--c-ink);
  }

  .ctl:active {
    background: var(--c-line);
  }

  .ctl.close:hover {
    background: var(--c-danger);
    color: #ffffff;
  }

  .ctl.close:active {
    background: var(--c-danger);
    color: #ffffff;
    filter: brightness(0.92);
  }
</style>
