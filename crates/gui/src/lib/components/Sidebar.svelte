<script lang="ts">
  import Icon from '../ui/Icon.svelte';
  import { productIds, productLabel } from '../bridge';
  import { t } from '../i18n.svelte';
  import type { AdapterInfo, Edition } from '../types';

  let {
    product = '',
    edition = '',
    adapters = [],
    theme,
    onToggleTheme,
    onNavigate,
    onOpenSettings,
  }: {
    product?: string;
    edition?: string;
    adapters?: AdapterInfo[];
    theme: 'light' | 'dark';
    onToggleTheme: () => void;
    onNavigate: (target: { product: string; edition: Edition }) => void;
    onOpenSettings: () => void;
  } = $props();

  let productList = $derived(productIds(adapters));
  let compact = $state(false);

  function editionFor(id: string) {
    const choices = adapters.filter((item) => item.product === id);
    return choices.find((item) => item.edition === edition)?.edition ?? choices[0].edition;
  }
</script>

{#snippet editions()}
  <div class="edition-list" role="group" aria-label={t('edition.title')}>
    {#each adapters.filter((item) => item.product === product) as adapter (adapter.edition)}
      {const label = $derived(t(adapter.edition === 'cli' ? 'edition.cli' : 'edition.app'))}
      <button
        type="button"
        aria-label={`${productLabel(product)} · ${label}`}
        title={label}
        aria-pressed={edition === adapter.edition}
        onclick={() => onNavigate(adapter)}
      >
        <Icon name={adapter.edition === 'cli' ? 'terminal' : 'monitor'} size={14} />
        <span>{label}</span>
      </button>
    {/each}
  </div>
{/snippet}

<aside class={['tool-bar', { compact }]}>
  <div class="wordmark" data-tauri-drag-region>
    <button
      class="icon-btn"
      aria-label={t('nav.sidebar')}
      title={t('nav.sidebar')}
      aria-expanded={!compact}
      onclick={() => (compact = !compact)}
    >
      <svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" aria-hidden="true">
        <rect x="1.5" y="2.5" width="13" height="11" rx="2" />
        <path d="M6 3v10" /><path d="M2 3h4v10H2z" fill="currentColor" stroke="none" opacity=".25" />
      </svg>
    </button>
    <svg width="20" height="20" viewBox="0 0 36 36" fill="currentColor" aria-hidden="true">
      <path d="M2 22C10 19 15 8 23 3C20 10 18 15 18 19C12 18 9 22 2 22Z"/>
      <path d="M2 26C12 26 14 18 22 23C26 26 30 24 34 21C30 28 25 31 19 28C13 25 8 31 2 26Z"/>
      <path d="M21 19L24 9L31 22Z" opacity=".7"/>
    </svg>
    <span>Cove</span>
  </div>
  <nav aria-label={t('nav.primary')}>
    <div class="nav-label">{t('nav.tools')}</div>
    {#each productList as id (id)}
      <button
        type="button"
        class="tool-link"
        title={productLabel(id)}
        aria-label={productLabel(id)}
        onclick={() => onNavigate({ product: id, edition: editionFor(id) })}
        aria-current={product === id ? 'page' : undefined}
      >
        <Icon name={id} size={16} />
        <span>{productLabel(id)}</span>
      </button>
      {#if product === id}{@render editions()}{/if}
    {/each}
  </nav>
  {#if productList.length}
    <div class="profile-picker min-w-0 flex-1 min-[760px]:hidden">
      <h1 class="truncate">{productLabel(product)}</h1>
      <span class="ml-auto rotate-90"><Icon name="chevron" size={13} /></span>
      <select
        aria-label={t('nav.tools')}
        value={product}
        onchange={(event) => {
          const id = event.currentTarget.value;
          onNavigate({ product: id, edition: editionFor(id) });
        }}
      >
        {#each productList as id (id)}
          <option value={id}>{productLabel(id)}</option>
        {/each}
      </select>
    </div>
  {/if}
  <div class="mobile-editions">{@render editions()}</div>
  <div class="sidebar-actions">
    <button class="icon-btn" aria-label={t(theme === 'light' ? 'settings.dark' : 'settings.light')} title={t('settings.theme')} onclick={onToggleTheme}>
      <Icon name={theme === 'light' ? 'moon' : 'sun'} size={18} />
    </button>
    <button class="sidebar-settings" onclick={onOpenSettings} aria-haspopup="dialog" aria-label={t('nav.settings')} title={t('nav.settings')}>
      <Icon name="settings" size={18} /><span class="max-[760px]:sr-only">{t('nav.settings')}</span>
    </button>
  </div>
</aside>
