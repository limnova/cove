<script lang="ts">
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

<aside class="flex min-h-0 flex-col border-r border-line bg-surface px-3.5 pt-[22px] pb-[18px] max-[760px]:flex-row max-[760px]:items-center max-[760px]:gap-2.5 max-[760px]:border-r-0 max-[760px]:border-b max-[760px]:px-3 max-[760px]:py-2">
  <div class="flex items-center gap-2.5 px-2 pb-6 max-[760px]:pr-1 max-[760px]:pb-0">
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
      <div class="mt-1 font-mono text-[9.5px] tracking-[0.14em] text-ink-3 max-[760px]:hidden">AI WORKSPACE</div>
    </div>
  </div>

  <nav class="flex flex-col gap-0.5 max-[760px]:flex-row" aria-label="Primary">
    {#each items as item (item.id)}
      <button
        type="button"
        class={{ 'nav-item': true, active: view === item.id }}
        onclick={() => onNavigate(item.id)}
        aria-current={view === item.id ? 'page' : undefined}
      >
        <Icon name={item.icon} size={17} />
        <span>{item.label}</span>
      </button>
    {/each}
  </nav>

  <div class="mt-auto flex flex-col gap-3.5 px-1.5 max-[760px]:m-0 max-[760px]:ml-auto max-[760px]:flex-row max-[760px]:items-center max-[760px]:p-0">
    <label class="switch -mx-0.5 rounded-sm px-2 py-1.5 transition-colors duration-120 ease-soft hover:bg-surface-2">
      <input
        type="checkbox"
        role="switch"
        aria-label="Dark theme"
        checked={theme === 'dark'}
        onchange={onToggleTheme}
      />
      <span class="switch-track" aria-hidden="true"><span class="switch-thumb"></span></span>
      <span>Dark theme</span>
    </label>

    <div class="flex min-w-0 flex-col gap-1 border-t border-line px-2 pt-3 max-[760px]:hidden" title={configPath}>
      <span class="eyebrow">CONFIG</span>
      <span
        class="mono overflow-hidden text-left text-[10.5px] text-ellipsis whitespace-nowrap text-ink-3 [direction:rtl]"
        aria-label={`Config file: ${configPath}`}>{configPath}</span
      >
    </div>
  </div>
</aside>

