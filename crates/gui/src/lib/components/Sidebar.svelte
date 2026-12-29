<script lang="ts">
  import { fade } from 'svelte/transition';
  import Icon from '../ui/Icon.svelte';

  type View = 'overview' | 'profiles' | 'products';
  type Theme = 'light' | 'dark';

  let {
    view,
    theme,
    configPath,
    onNavigate,
    onToggleTheme,
  }: {
    view: View;
    theme: Theme;
    configPath: string;
    onNavigate: (view: View) => void;
    onToggleTheme: () => void;
  } = $props();

  const items: { id: View; label: string; icon: string }[] = [
    { id: 'overview', label: 'Overview', icon: 'overview' },
    { id: 'profiles', label: 'Profiles', icon: 'profiles' },
    { id: 'products', label: 'Products', icon: 'products' },
  ];
</script>

<aside class="sidebar">
  <div class="brand">
    <svg class="brand-mark" width="26" height="26" viewBox="0 0 26 26" fill="none" aria-hidden="true">
      <path
        d="M3 15.5c2.5 0 2.5-4 5-4s2.5 4 5 4 2.5-4 5-4 2.5 4 5 4"
        stroke="currentColor"
        stroke-width="2.1"
        stroke-linecap="round"
      />
      <path
        d="M5 20c2 0 2-2.6 4-2.6s2 2.6 4 2.6 2-2.6 4-2.6 2 2.6 4 2.6"
        stroke="currentColor"
        stroke-width="1.4"
        stroke-linecap="round"
        opacity="0.45"
      />
    </svg>
    <div>
      <div class="brand-name">cove</div>
      <div class="brand-sub">AI WORKSPACE</div>
    </div>
  </div>

  <nav class="nav" aria-label="Primary">
    {#each items as item (item.id)}
      <button
        class={{ 'nav-item': true, active: view === item.id }}
        onclick={() => onNavigate(item.id)}
        aria-current={view === item.id ? 'page' : undefined}
      >
        <Icon name={item.icon} size={17} />
        <span>{item.label}</span>
      </button>
    {/each}
  </nav>

  <div class="sidebar-foot">
    <button class="theme-btn" onclick={onToggleTheme}>
      {#key theme}
        <span class="theme-icon" in:fade={{ duration: 140 }}>
          <Icon name={theme === 'light' ? 'moon' : 'sun'} size={15} />
        </span>
      {/key}
      <span>{theme === 'light' ? 'Dark mode' : 'Light mode'}</span>
    </button>

    <div class="config" title={configPath}>
      <span class="eyebrow">CONFIG</span>
      <span class="config-path mono">{configPath}</span>
    </div>
  </div>
</aside>

<style>
  .sidebar {
    display: flex;
    flex-direction: column;
    padding: 22px 14px 18px;
    background: var(--c-surface);
    border-right: 1px solid var(--c-line);
    min-height: 0;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 8px 24px;
  }

  .brand-mark {
    color: var(--c-accent);
    flex: none;
  }

  .brand-name {
    font-size: var(--text-xl);
    font-weight: 650;
    letter-spacing: -0.04em;
    line-height: 1;
  }

  .brand-sub {
    margin-top: 4px;
    font-family: var(--font-mono);
    font-size: 9.5px;
    letter-spacing: 0.14em;
    color: var(--c-ink-3);
  }

  .nav {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .nav-item {
    position: relative;
    display: flex;
    align-items: center;
    gap: 10px;
    height: 36px;
    padding: 0 10px;
    border-radius: var(--r-sm);
    font-size: var(--text-base);
    font-weight: 500;
    color: var(--c-ink-2);
    transition:
      background-color var(--t-fast) var(--e-out),
      color var(--t-fast) var(--e-out),
      transform 90ms var(--e-out);
  }

  .nav-item::before {
    content: '';
    position: absolute;
    left: -14px;
    top: 8px;
    bottom: 8px;
    width: 2px;
    border-radius: 2px;
    background: var(--c-accent);
    transform: scaleY(0);
    transition: transform var(--t-base) var(--e-spring);
  }

  .nav-item:hover {
    background: var(--c-surface-2);
    color: var(--c-ink);
  }

  .nav-item:active {
    transform: scale(0.98);
  }

  .nav-item.active {
    background: var(--c-accent-soft);
    color: var(--c-accent);
  }

  .nav-item.active::before {
    transform: scaleY(1);
  }

  .sidebar-foot {
    margin-top: auto;
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 0 6px;
  }

  .theme-btn {
    display: flex;
    align-items: center;
    gap: 9px;
    height: 34px;
    padding: 0 8px;
    border-radius: var(--r-sm);
    font-size: var(--text-sm);
    color: var(--c-ink-2);
    transition:
      background-color var(--t-fast) var(--e-out),
      color var(--t-fast) var(--e-out);
  }

  .theme-btn:hover {
    background: var(--c-surface-2);
    color: var(--c-ink);
  }

  .theme-icon {
    display: inline-flex;
  }

  .config {
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 10px 8px 0;
    border-top: 1px solid var(--c-line);
    min-width: 0;
  }

  .config-path {
    font-size: 10.5px;
    color: var(--c-ink-3);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    direction: rtl;
    text-align: left;
  }
</style>
