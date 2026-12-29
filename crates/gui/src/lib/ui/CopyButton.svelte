<script lang="ts">
  import Icon from './Icon.svelte';
  import { copyText } from '../clipboard';
  import { toast } from '../toast.svelte';

  let { value, label = 'Copy' }: { value: string; label?: string } = $props();

  async function copy() {
    const ok = await copyText(value);
    if (ok) toast('Copied to clipboard', 'info');
    else toast('Could not copy to clipboard', 'error');
  }
</script>

<button type="button" class="icon-btn" aria-label={label} title={label} onclick={copy}>
  <Icon name="copy" size={13} />
</button>
