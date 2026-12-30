<script lang="ts">
  let { name, size = 16 }: { name: string; size?: number } = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width="1.75"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  {#if name === 'claude-code'}
    <path stroke-width="2.5" d="m12 2 .3 20M2 12l20 .3M7 3.4l10 17.2M3.4 7l17.2 10M17 3.4 7 20.6M20.6 7 3.4 17" />
  {:else if name === 'codex'}
    <path d="M5 6.5q6-6 14 0c2.7 2.1 4 10 1 12q-3 2.5-8 .2-5 2.3-8-.2c-3-2-1.7-9.9 1-12zM7 10l3 3-3 3m6 0h4" />
  {:else if name === 'opencode'}
    <path fill="currentColor" fill-rule="evenodd" stroke="none" d="M3 3h18v18H3zm4 4v10h10V7z" />
    <path fill="currentColor" stroke="none" opacity=".4" d="M7 11h6v6H7z"/>
  {:else if name === 'qoder'}
    <path stroke-width="2.6" d="M14 20a8.5 8.5 0 1 1 6-6m-8-2 8 8" />
  {:else if name === 'antigravity'}
    <path stroke-width="3" d="M2 19c7-3 7-15 10-15s3 12 10 15" />
  {:else if name === 'fork'}
    <circle cx="6" cy="5" r="2.5"/><circle cx="18" cy="5" r="2.5"/><circle cx="12" cy="19" r="2.5"/>
    <path d="M6 8v1q0 3 3 3h6q3 0 3-3V8m-6 4v4"/>
  {:else if name === 'history'}
    <path d="M3 11a9 9 0 1 1 2 7M3 5v6h6m3-4v5l3 2"/>
  {:else if name === 'file'}
    <path d="M5 4q0-2 2-2h7l5 5v13q0 2-2 2H7q-2 0-2-2zM14 2v6h5m-10 5h6m-6 4h4" />
  {:else if name === 'chevron'}
    <path d="m9 6 6 6-6 6" />
  {:else if name === 'server'}
    <rect x="3" y="4" width="18" height="6" rx="2"/><rect x="3" y="14" width="18" height="6" rx="2"/><path d="M7 7h.5M7 17h.5"/>
  {:else if name === 'sliders'}
    <path d="M3 7h3m5 0h10M3 17h10m5 0h3"/><circle cx="8.5" cy="7" r="2.5"/><circle cx="15.5" cy="17" r="2.5"/>
  {:else if name === 'spark'}
    <path d="M10 3q1 9 8 10-7 1-8 9-1-8-8-9 7-1 8-10zm9-1v6m-3-3h6"/>
  {:else if name === 'globe'}
    <circle cx="12" cy="12" r="9"/><ellipse cx="12" cy="12" rx="4" ry="9"/><path d="M3 12h18"/>
  {:else if name === 'play'}
    <path d="M6 4q0-2 2-1l13 8q1 1 0 2L8 21q-2 1-2-1z"/>
  {:else if name === 'overview'}
    <rect x="3" y="3" width="7" height="7" rx="1.5" />
    <rect x="14" y="3" width="7" height="7" rx="1.5" />
    <rect x="3" y="14" width="7" height="7" rx="1.5" />
    <rect x="14" y="14" width="7" height="7" rx="1.5" />
  {:else if name === 'profiles'}
    <rect x="3" y="5" width="18" height="14" rx="2.5" />
    <path d="M7.5 10h5M7.5 14h3" />
    <circle cx="16.5" cy="12" r="1.75" />
  {:else if name === 'products'}
    <path d="M12 3 4 7.5v9L12 21l8-4.5v-9z" />
    <path d="M4 7.5 12 12l8-4.5M12 12v9" />
  {:else if name === 'sun'}
    <circle cx="12" cy="12" r="4" />
    <path d="M12 2.5v2M12 19.5v2M4.6 4.6 6 6M18 18l1.4 1.4M2.5 12h2M19.5 12h2M4.6 19.4 6 18M18 6l1.4-1.4" />
  {:else if name === 'moon'}
    <path d="M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5z" />
  {:else if name === 'check-circle'}
    <circle cx="12" cy="12" r="9.25" />
    <path d="m8 12 2.75 2.75L16 9.5" />
  {:else if name === 'check'}
    <path d="m5 12.5 4.5 4.5L19 7.5" />
  {:else if name === 'terminal'}
    <path d="m5 8 4 4-4 4M12.5 16H19" />
  {:else if name === 'monitor'}
    <rect x="3" y="4" width="18" height="12" rx="2" />
    <path d="M8 20h8M12 16v4" />
  {:else if name === 'folder'}
    <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />
  {:else if name === 'arrow'}
    <path d="M5 12h14M13 6l6 6-6 6" />
  {:else if name === 'dot'}
    <circle cx="12" cy="12" r="3" fill="currentColor" stroke="none" />
  {:else if name === 'plus'}
    <path d="M12 5v14M5 12h14" />
  {:else if name === 'x'}
    <path d="m6 6 12 12M18 6 6 18" />
  {:else if name === 'pencil'}
    <path d="M4 20h4L19 9a2.1 2.1 0 0 0-3-3L5 17z" />
    <path d="m14.5 7.5 2 2" />
  {:else if name === 'copy'}
    <rect x="8" y="8" width="12" height="12" rx="2" />
    <path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2" />
  {:else if name === 'info'}
    <circle cx="12" cy="12" r="9" />
    <path d="M12 11v5M12 7.5v.5" />
  {:else if name === 'alert'}
    <path d="M12 4 2.8 19.5h18.4z" />
    <path d="M12 10v4M12 16.8v.2" />
  {:else if name === 'trash'}
    <path d="M4 7h16M9 7V5a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2M6 7l1 12a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-12" />
  {:else if name === 'settings'}
    <path
      d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"
    />
    <circle cx="12" cy="12" r="3" />
  {/if}
</svg>
