<script lang="ts">
  import Icon from './Icon.svelte';
  import { copyText } from '../clipboard';
  import { toast } from '../toast.svelte';
  import { t } from '../i18n.svelte';

  let { value, label }: { value: string; label?: string } = $props();

  async function copy() {
    const ok = await copyText(value);
    if (ok) toast(t('common.copied'), 'info');
    else toast(t('common.copyFailed'), 'error');
  }
</script>

<button type="button" class="icon-btn" aria-label={label ?? t('common.copy')} title={label ?? t('common.copy')} onclick={copy}>
  <Icon name="copy" size={13} />
</button>
