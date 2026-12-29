<script lang="ts">
  import Icon from '../ui/Icon.svelte';
  import { t, type MessageKey } from '../i18n.svelte';

  type View = 'overview' | 'profiles' | 'products';

  let {
    view,
    onNavigate,
    onOpenSettings,
  }: {
    view: View;
    onNavigate: (view: View) => void;
    onOpenSettings: () => void;
  } = $props();

  const items: { id: View; label: MessageKey; icon: string }[] = [
    { id: 'overview', label: 'nav.overview', icon: 'overview' },
    { id: 'profiles', label: 'nav.profiles', icon: 'profiles' },
    { id: 'products', label: 'nav.products', icon: 'products' },
  ];
</script>

<aside class="flex min-h-0 min-w-0 flex-col border-r border-line bg-surface px-3.5 pt-[22px] pb-[18px] max-[760px]:flex-row max-[760px]:items-center max-[760px]:gap-2.5 max-[760px]:border-r-0 max-[760px]:border-b max-[760px]:px-3 max-[760px]:py-2">
  <div class="flex flex-none items-center gap-2.5 px-2 pb-6 max-[760px]:pr-1 max-[760px]:pb-0">
    <svg class="flex-none text-accent" width="26" height="26" viewBox="0 0 26 26" fill="none" aria-hidden="true">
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
    <div class="min-w-0">
      <div class="text-xl leading-none font-[650] tracking-[-0.04em]">cove</div>
      <div class="mt-1 font-mono text-2xs tracking-[0.12em] text-ink-3 max-[760px]:hidden">AI WORKSPACE</div>
    </div>
  </div>

  <nav class="flex flex-col gap-0.5 max-[760px]:min-w-0 max-[760px]:flex-row" aria-label={t('nav.primary')}>
    {#each items as item (item.id)}
      <button
        type="button"
        class={{ 'nav-item': true, active: view === item.id }}
        onclick={() => onNavigate(item.id)}
        aria-current={view === item.id ? 'page' : undefined}
        title={t(item.label)}
      >
        <Icon name={item.icon} size={17} />
        <span class="max-[600px]:sr-only">{t(item.label)}</span>
      </button>
    {/each}
  </nav>

  <div class="mt-auto flex flex-col gap-1 px-1.5 max-[760px]:m-0 max-[760px]:ml-auto max-[760px]:p-0">
    <button
      type="button"
      class="nav-item"
      onclick={onOpenSettings}
      aria-haspopup="dialog"
      title={t('nav.settings')}
    >
      <Icon name="settings" size={17} />
      <span class="max-[600px]:sr-only">{t('nav.settings')}</span>
    </button>
  </div>
</aside>

