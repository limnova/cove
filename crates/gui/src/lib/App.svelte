<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { loadState, productIds, productLabel } from './bridge';
  import { t } from './i18n.svelte';
  import type { AppState, Edition } from './types';
  import Sidebar from './components/Sidebar.svelte';
  import TitleBar from './components/TitleBar.svelte';
  import ProductsView from './components/ProductsView.svelte';
  import Toasts from './ui/Toasts.svelte';
  import SettingsDialog from './components/SettingsDialog.svelte';

  type Theme = 'light' | 'dark';

  const initial = readLocation();
  let productFocus = $state(initial.product);
  let editionFocus = $state<Edition | ''>(initial.edition);
  let theme = $state<Theme>(readTheme());
  let workspace = $state<AppState | null>(null);
  let loadError = $state<string | null>(null);
  let loading = $state(true);
  let settingsOpen = $state(false);
  let main = $state<HTMLElement | null>(null);

  let productList = $derived(workspace ? productIds(workspace.adapters) : []);
  let activeProduct = $derived(
    productList.length ? (productList.includes(productFocus) ? productFocus : productList[0]) : '',
  );
  let activeEditions = $derived(
    workspace && activeProduct ? workspace.adapters.filter((adapter) => adapter.product === activeProduct) : [],
  );
  let activeEdition = $derived<Edition | ''>(
    editionFocus && activeEditions.some((adapter) => adapter.edition === editionFocus)
      ? editionFocus
      : (activeEditions[0]?.edition ?? ''),
  );
  let viewTitle = $derived(
    activeProduct
      ? `${productLabel(activeProduct)} · ${t(activeEdition === 'app' ? 'edition.app' : 'edition.cli')}`
      : t('nav.products'),
  );

  function parseEdition(value: string): Edition | '' {
    return value === 'cli' || value === 'app' ? value : '';
  }

  function readLocation(): { product: string; edition: Edition | '' } {
    const hash = window.location.hash.replace(/^#\/?/, '');
    const parts = hash.split('/');
    if (parts[0] === 'products') {
      return {
        product: parts[1] ? decodeURIComponent(parts[1]) : '',
        edition: parseEdition(parts[2] ?? ''),
      };
    }
    return { product: '', edition: '' };
  }

  function navigate(target: { product: string; edition: Edition }) {
    if (activeProduct === target.product && activeEdition === target.edition) return;
    productFocus = target.product;
    editionFocus = target.edition;
    history.pushState(null, '', `#products/${encodeURIComponent(target.product)}/${target.edition}`);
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
    const changed = next.product !== productFocus || next.edition !== editionFocus;
    productFocus = next.product;
    editionFocus = next.edition;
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
    document.title = `Cove — ${viewTitle}`;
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

<div class="flex h-dvh max-[760px]:flex-col">
  <Sidebar
    {theme}
    onToggleTheme={() => (theme = theme === 'light' ? 'dark' : 'light')}
    product={activeProduct}
    edition={activeEdition}
    adapters={workspace?.adapters ?? []}
    onNavigate={navigate}
    onOpenSettings={() => (settingsOpen = true)}
  />

  <div class="flex min-h-0 min-w-0 flex-1 flex-col">
    <TitleBar product={activeProduct} edition={activeEdition} />
    <main class="min-h-0 min-w-0 flex-1 overflow-y-auto scroll-pb-32 focus:outline-none" bind:this={main} tabindex="-1">
      {#if loadError}
        <div class="mx-auto my-12 flex max-w-[560px] items-center justify-between gap-4 rounded-md border border-danger bg-surface px-[18px] py-4 text-sm text-danger" role="alert">
          <div>
            <strong>{t('app.loadError')}</strong>
            <p class="mt-0.5 text-ink-2 [overflow-wrap:anywhere]">{loadError}</p>
          </div>
          <button class="btn ghost sm" onclick={() => void load()}>{t('app.retry')}</button>
        </div>
      {:else if workspace}
        <ProductsView
          state={workspace}
          focusProduct={activeProduct}
          focusEdition={activeEdition}
          onsaved={updateWorkspace}
        />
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
