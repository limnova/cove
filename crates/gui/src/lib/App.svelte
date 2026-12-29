<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { fly } from 'svelte/transition';
  import { loadState } from './bridge';
  import { motionMs } from './motion';
  import { t } from './i18n.svelte';
  import type { AppState } from './types';
  import Sidebar from './components/Sidebar.svelte';
  import TitleBar from './components/TitleBar.svelte';
  import OverviewView from './components/OverviewView.svelte';
  import ProfilesView from './components/ProfilesView.svelte';
  import ProductsView from './components/ProductsView.svelte';
  import Toasts from './ui/Toasts.svelte';
  import SettingsDialog from './components/SettingsDialog.svelte';

  type View = 'overview' | 'profiles' | 'products';
  type Theme = 'light' | 'dark';

  const viewTitles = $derived<Record<View, string>>({
    overview: t('nav.overview'),
    profiles: t('nav.profiles'),
    products: t('nav.products'),
  });

  const initial = readLocation();
  let view = $state<View>(initial.view);
  let productFocus = $state(initial.product);
  let theme = $state<Theme>(readTheme());
  let workspace = $state<AppState | null>(null);
  let loadError = $state<string | null>(null);
  let loading = $state(true);
  let settingsOpen = $state(false);
  let main = $state<HTMLElement | null>(null);
  let viewKey = $derived(view === 'products' ? `products:${productFocus}` : view);

  function readLocation(): { view: View; product: string } {
    const hash = window.location.hash.replace(/^#\/?/, '');
    if (hash === 'profiles') return { view: 'profiles', product: '' };
    if (hash === 'products') return { view: 'products', product: '' };
    if (hash.startsWith('products/')) {
      return { view: 'products', product: decodeURIComponent(hash.slice('products/'.length)) };
    }
    return { view: 'overview', product: '' };
  }

  function navigate(next: View, options: { product?: string } = {}) {
    const product = next === 'products' ? (options.product ?? '') : '';
    if (view === next && productFocus === product) return;
    view = next;
    productFocus = product;
    history.pushState(null, '', product ? `#products/${encodeURIComponent(product)}` : `#${next}`);
    focusMain();
  }

  async function focusMain() {
    await tick();
    if (!main) return;
    main.scrollTop = 0;
    main.focus({ preventScroll: true });
  }

  function syncFromLocation() {
    const next = readLocation();
    const changed = next.view !== view || next.product !== productFocus;
    view = next.view;
    productFocus = next.product;
    if (changed) void focusMain();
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

  $effect(() => {
    document.title = `Cove — ${viewTitles[view]}`;
  });

  function updateWorkspace(next: AppState) {
    workspace = next;
  }

  async function load() {
    loading = true;
    loadError = null;
    try {
      workspace = await loadState();
    } catch (cause) {
      loadError = cause instanceof Error ? cause.message : String(cause);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    window.addEventListener('hashchange', syncFromLocation);
    window.addEventListener('popstate', syncFromLocation);
    void load();
    return () => {
      window.removeEventListener('hashchange', syncFromLocation);
      window.removeEventListener('popstate', syncFromLocation);
    };
  });
</script>

<div class="flex h-screen flex-col">
  <TitleBar title={viewTitles[view]} />
  <div class="grid min-h-0 flex-1 grid-cols-[228px_minmax(0,1fr)] max-[760px]:grid-cols-1 max-[760px]:grid-rows-[auto_minmax(0,1fr)]">
    <Sidebar
      {view}
      onNavigate={(next) => navigate(next)}
      onOpenSettings={() => (settingsOpen = true)}
    />

    <main class="min-w-0 overflow-y-auto px-10 pt-[34px] pb-12 focus:outline-none max-[760px]:px-[18px] max-[760px]:pt-6 max-[760px]:pb-9" bind:this={main} tabindex="-1">
      {#if loadError}
        <div class="mx-auto my-12 flex max-w-[560px] items-center justify-between gap-4 rounded-md border border-danger bg-surface px-[18px] py-4 text-sm text-danger" role="alert">
          <div>
            <strong>{t('app.loadError')}</strong>
            <p class="mt-0.5 text-ink-2 [overflow-wrap:anywhere]">{loadError}</p>
          </div>
          <button class="btn ghost sm" onclick={() => void load()}>{t('app.retry')}</button>
        </div>
      {:else if workspace}
        {#key viewKey}
          <div class="mx-auto w-full max-w-[1200px] 2xl:max-w-[1440px]" in:fly={{ y: 10, duration: motionMs(240) }}>
            {#if view === 'overview'}
              <OverviewView
                state={workspace}
                onOpenProfiles={() => navigate('profiles')}
                onOpenProducts={() => navigate('products')}
                onOpenProduct={(product) => navigate('products', { product })}
                onsaved={updateWorkspace}
              />
            {:else if view === 'profiles'}
              <ProfilesView state={workspace} onsaved={updateWorkspace} />
            {:else}
              <ProductsView
                state={workspace}
                focusProduct={productFocus}
                onsaved={updateWorkspace}
                onOpenProfiles={() => navigate('profiles')}
              />
            {/if}
          </div>
        {/key}
      {:else if loading}
        <div class="grid h-[60vh] place-items-center" role="status" aria-label={t('app.loading')}>
          <span class="loading-mark"></span>
        </div>
      {/if}
    </main>
  </div>
  <Toasts />

  {#if settingsOpen}
    <SettingsDialog
      {theme}
      configPath={workspace?.configPath ?? '…'}
      cwd={workspace?.cwd ?? '…'}
      onSetTheme={(next) => (theme = next)}
      onclose={() => (settingsOpen = false)}
    />
  {/if}
</div>

