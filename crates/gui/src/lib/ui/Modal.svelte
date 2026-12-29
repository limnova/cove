<script lang="ts">
  import type { Snippet } from 'svelte';
  import { fade, fly } from 'svelte/transition';

  let {
    title,
    subtitle,
    onclose,
    children,
  }: {
    title: string;
    subtitle?: string;
    onclose: () => void;
    children: Snippet;
  } = $props();

  function handleKey(event: KeyboardEvent) {
    if (event.key === 'Escape') onclose();
  }
</script>

<svelte:window onkeydown={handleKey} />

<div
  class="scrim"
  role="presentation"
  onclick={(event) => {
    if (event.target === event.currentTarget) onclose();
  }}
  transition:fade={{ duration: 160 }}
>
  <div class="panel card" role="dialog" aria-modal="true" aria-label={title} transition:fly={{ y: 10, duration: 230 }}>
    <header class="panel-head">
      <div>
        <h2>{title}</h2>
        {#if subtitle}
          <p class="sub">{subtitle}</p>
        {/if}
      </div>
      <button class="close" onclick={onclose} aria-label="Close">
        <svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true">
          <path d="m3 3 8 8m0-8-8 8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" />
        </svg>
      </button>
    </header>
    <div class="panel-body">
      {@render children()}
    </div>
  </div>
</div>

<style>
  .scrim {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: grid;
    place-items: center;
    padding: 24px;
    background: rgb(18 19 17 / 42%);
    backdrop-filter: blur(2px);
  }

  .panel {
    display: flex;
    flex-direction: column;
    width: min(620px, 100%);
    max-height: calc(100vh - 64px);
    background: var(--c-bg);
    border: 1px solid var(--c-line);
    box-shadow: var(--shadow-2);
    overflow: hidden;
  }

  .panel-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 16px;
    padding: 18px 22px 14px;
    border-bottom: 1px solid var(--c-line);
    background: var(--c-surface);
  }

  h2 {
    font-size: var(--text-xl);
    letter-spacing: -0.03em;
  }

  .sub {
    margin-top: 4px;
    font-size: var(--text-sm);
    color: var(--c-ink-2);
  }

  .close {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    margin-right: -4px;
    border-radius: var(--r-sm);
    color: var(--c-ink-2);
    transition:
      background-color var(--t-fast) var(--e-out),
      color var(--t-fast) var(--e-out);
  }

  .close:hover {
    background: var(--c-surface-2);
    color: var(--c-ink);
  }

  .panel-body {
    padding: 18px 22px 22px;
    overflow-y: auto;
  }
</style>
