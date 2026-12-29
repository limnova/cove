<script lang="ts">
  import { onMount } from 'svelte';
  import { fly } from 'svelte/transition';
  import { loadState } from './bridge';
  import type { AppState } from './types';
  import Sidebar from './components/Sidebar.svelte';
  import TitleBar from './components/TitleBar.svelte';
  import OverviewView from './components/OverviewView.svelte';
  import ProfilesView from './components/ProfilesView.svelte';
  import ProductsView from './components/ProductsView.svelte';

  type View = 'overview' | 'profiles' | 'products';
  type Theme = 'light' | 'dark';

  let view = $state<View>(readView());
  let theme = $state<Theme>(readTheme());
  let workspace = $state<AppState | null>(null);
  let error = $state<string | null>(null);

  function readView(): View {
    const hash = window.location.hash.replace('#', '');
    return hash === 'profiles' || hash === 'products' ? hash : 'overview';
  }

  function navigate(next: View) {
    view = next;
    history.replaceState(null, '', `#${next}`);
  }

  function readTheme(): Theme {
    const saved = localStorage.getItem('cove.theme');
    if (saved === 'light' || saved === 'dark') return saved;
    return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
  }

  $effect(() => {
    document.documentElement.dataset.theme = theme;
    localStorage.setItem('cove.theme', theme);
  });

  function updateWorkspace(next: AppState) {
    workspace = next;
  }

  onMount(async () => {
    try {
      workspace = await loadState();
    } catch (cause) {
      error = cause instanceof Error ? cause.message : String(cause);
    }
  });
</script>

<div class="frame">
  <TitleBar />
  <div class="shell">
    <Sidebar
      {view}
      {theme}
      configPath={workspace?.configPath ?? '…'}
      onNavigate={navigate}
      onToggleTheme={() => (theme = theme === 'light' ? 'dark' : 'light')}
    />

    <main class="main">
      {#if error}
        <div class="notice" role="alert">Could not load workspace: {error}</div>
      {:else if workspace}
        {#key view}
          <div class="view" in:fly={{ y: 10, duration: 240 }}>
            {#if view === 'overview'}
              <OverviewView
                state={workspace}
                onOpenProfiles={() => navigate('profiles')}
                onOpenProducts={() => navigate('products')}
                onsaved={updateWorkspace}
              />
            {:else if view === 'profiles'}
              <ProfilesView state={workspace} onsaved={updateWorkspace} />
            {:else}
              <ProductsView adapters={workspace.adapters} />
            {/if}
          </div>
        {/key}
      {:else}
        <div class="loading" aria-label="Loading">
          <span class="loading-mark"></span>
        </div>
      {/if}
    </main>
  </div>
</div>

<style>
  .frame {
    display: flex;
    flex-direction: column;
    height: 100vh;
  }

  .shell {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: 228px minmax(0, 1fr);
  }

  .main {
    overflow-y: auto;
    padding: 34px 40px 48px;
    min-width: 0;
  }

  .view {
    max-width: 980px;
    margin: 0 auto;
  }

  .notice {
    max-width: 560px;
    margin: 48px auto;
    padding: 16px 18px;
    border: 1px solid var(--c-danger);
    border-radius: var(--r-md);
    background: var(--c-surface);
    color: var(--c-danger);
    font-size: var(--text-sm);
  }

  .loading {
    display: grid;
    place-items: center;
    height: 60vh;
  }

  .loading-mark {
    width: 18px;
    height: 18px;
    border-radius: 50%;
    border: 2px solid var(--c-line);
    border-top-color: var(--c-accent);
    animation: spin 700ms linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  @media (max-width: 760px) {
    .shell {
      grid-template-columns: 1fr;
    }
    .main {
      padding: 24px 18px 36px;
    }
  }
</style>
