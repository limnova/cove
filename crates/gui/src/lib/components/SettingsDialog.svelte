<script lang="ts">
  import Modal from '../ui/Modal.svelte';
  import Icon from '../ui/Icon.svelte';
  import CopyButton from '../ui/CopyButton.svelte';
  import { locale, setLocale, t } from '../i18n.svelte';

  let {
    theme,
    configPath,
    cwd,
    onSetTheme,
    onclose,
  }: {
    theme: 'light' | 'dark';
    configPath: string;
    cwd: string;
    onSetTheme: (theme: 'light' | 'dark') => void;
    onclose: () => void;
  } = $props();
</script>

<Modal title={t('settings.title')} subtitle={t('settings.subtitle')} size="lg" {onclose}>
  <div class="flex flex-col gap-5">
    <section aria-labelledby="settings-appearance-heading">
      <h3 id="settings-appearance-heading" class="eyebrow">{t('settings.appearance')}</h3>
      <div class="mt-2 divide-y divide-line rounded-md border border-line bg-surface">
        <div class="flex items-center justify-between gap-4 px-4 py-3 max-[520px]:flex-col max-[520px]:items-start max-[520px]:gap-2">
          <div class="min-w-0">
            <div class="text-sm font-semibold text-ink">{t('settings.theme')}</div>
            <p class="text-xs text-ink-3">{t('settings.themeHint')}</p>
          </div>
          <div
            class="seg w-[168px] shrink-0 max-[520px]:w-full"
            role="group"
            aria-label={t('settings.theme')}
            style="--idx: {theme === 'dark' ? 1 : 0}; --count: 2"
          >
            <span class="seg-thumb"></span>
            <button
              type="button"
              class={['flex items-center justify-center gap-1', theme === 'light' && 'on']}
              aria-pressed={theme === 'light'}
              data-autofocus={theme === 'light' ? 'true' : undefined}
              onclick={() => onSetTheme('light')}
            >
              <Icon name="sun" size={13} /> {t('settings.light')}
            </button>
            <button
              type="button"
              class={['flex items-center justify-center gap-1', theme === 'dark' && 'on']}
              aria-pressed={theme === 'dark'}
              data-autofocus={theme === 'dark' ? 'true' : undefined}
              onclick={() => onSetTheme('dark')}
            >
              <Icon name="moon" size={13} /> {t('settings.dark')}
            </button>
          </div>
        </div>

        <div class="flex items-center justify-between gap-4 px-4 py-3 max-[520px]:flex-col max-[520px]:items-start max-[520px]:gap-2">
          <div class="min-w-0">
            <div class="text-sm font-semibold text-ink">{t('settings.language')}</div>
            <p class="text-xs text-ink-3">{t('settings.languageHint')}</p>
          </div>
          <div
            class="seg w-[132px] shrink-0 max-[520px]:w-full"
            role="group"
            aria-label={t('settings.language')}
            style="--idx: {locale.current === 'zh' ? 1 : 0}; --count: 2"
          >
            <span class="seg-thumb"></span>
            <button
              type="button"
              class={{ on: locale.current === 'en' }}
              aria-pressed={locale.current === 'en'}
              onclick={() => setLocale('en')}
            >
              EN
            </button>
            <button
              type="button"
              class={{ on: locale.current === 'zh' }}
              aria-pressed={locale.current === 'zh'}
              onclick={() => setLocale('zh')}
            >
              中文
            </button>
          </div>
        </div>
      </div>
    </section>

    <section aria-labelledby="settings-config-heading">
      <h3 id="settings-config-heading" class="eyebrow">{t('settings.configuration')}</h3>
      <div class="mt-2 divide-y divide-line rounded-md border border-line bg-surface">
        <div class="px-4 py-3">
          <div class="text-sm font-semibold text-ink">{t('settings.configFile')}</div>
          <div class="mt-1 flex items-center gap-1.5">
            <span class="mono min-w-0 flex-1 text-xs break-all text-ink-2">{configPath}</span>
            <CopyButton value={configPath} label={t('settings.copyConfigPath')} />
          </div>
          <p class="mt-1 text-xs text-ink-3">{t('settings.configFileHint')}</p>
        </div>
        <div class="px-4 py-3">
          <div class="text-sm font-semibold text-ink">{t('settings.workspace')}</div>
          <div class="mt-1 flex items-center gap-1.5">
            <span class="mono min-w-0 flex-1 text-xs break-all text-ink-2">{cwd}</span>
            <CopyButton value={cwd} label={t('settings.copyWorkspace')} />
          </div>
          <p class="mt-1 text-xs text-ink-3">{t('settings.workspaceHint')}</p>
        </div>
      </div>
    </section>
  </div>

  {#snippet footer()}
    <span class="flex-1"></span>
    <button type="button" class="btn primary" onclick={onclose}>{t('common.done')}</button>
  {/snippet}
</Modal>
