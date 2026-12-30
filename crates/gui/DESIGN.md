# Cove UI Design System

Cove uses a tool sidebar and one configuration workspace. The layout follows the compact lists, nested navigation and inline editors in [Magpie’s desktop UI](https://github.com/yetone/magpie/tree/04b955eecbd77f1551a6da3dd0a5b35407a36687/internal/gui/assets). Cove keeps its own Svelte components, Tailwind utilities and Tauri window controls.

## 1. Palette

Define colors in `src/app.css`. Use neutral surfaces for navigation and forms, graphite for the primary action and indigo for keyboard focus.

| Token | Light | Dark | Use |
|---|---|---|---|
| `--c-bg` | #F4F4F6 | #1A1A1E | Window and sidebar |
| `--c-surface` | #FFFFFF | #232327 | Lists and selected tool |
| `--c-editor` | #F9F9FB | #1F1F23 | Inline editor |
| `--c-field` | #FFFFFF | #27272D | Text fields |
| `--c-ink` | #1C1C21 | #EDEDF1 | Primary text, main action and active switch |
| `--c-ink-2` | #4B4B53 | #B9B9C1 | Secondary text |
| `--c-ink-3` | #68686F | #A1A1AA | Metadata and icons |
| `--c-control-edge` | #898990 | #797982 | Input bottom edge and inactive switch |
| `--c-accent` | #4F46E5 | #A5B4FC | Focus and links |
| `--c-ok` / `--c-warn` / `--c-danger` | #137644 / #9A4B08 / #B82732 | #6FD99B / #FFC276 / #F28B82 | Status |

## 2. Typography

Use the system UI font with Microsoft YaHei UI and PingFang SC for Chinese. Use the system monospace stack for paths and technical values. Instrument Sans and JetBrains Mono remain bundled fallbacks.

- Use the 13px body size for navigation and labels, 14px for row headings, 12px for paths and hints, and 11px for navigation captions and protocol tags.
- Keep headings modest. Use weight and spacing to distinguish rows from editable values.

## 3. Space, shape, depth

- The sidebar is 212px wide, 184px below 860px, or 54px when collapsed. Below 760px use a top tool picker and edition buttons. Below 620px stack labels over inputs and give paths their own row.
- Align the brand and breadcrumb in a 46px header. Keep the action bar visible while the workspace scrolls.
- Use 16px workspace gutters and a centered content width up to 1024px. Separate lists by 10px. Use 12px corners on lists and 6–7px on controls and navigation.
- Align editor content with its row title. Use fine dividers for nested rows and a quiet shadow for the selected tool.

## 4. Motion

Keep navigation and focus changes brief. Avoid moving the editor during tool changes so the shared draft stays in place.

| Token | Value | Meaning |
|---|---|---|
| `--e-out` | `cubic-bezier(0.22, 1, 0.36, 1)` | Entrances, hovers, reveals |
| `--e-in-out` | `cubic-bezier(0.65, 0, 0.35, 1)` | Symmetric moves |
| `--e-spring` | `cubic-bezier(0.34, 1.35, 0.64, 1)` | Switch and segmented thumbs |
| `--t-fast` | 120ms | Hover, color |
| `--t-base` | 180ms | Sidebar and focus |
| `--t-slow` | 280ms | Panel change |

Concrete recipes:

- Press: `transform: scale(0.97–0.985)` at 90ms — the "anticipation" before release.
- Sidebar width changes over 180ms. The edition buttons follow the active tool.
- The segmented thumb moves in 260ms with spring easing.
- Dialog: scrim fades 160ms, panel rises 10px over 230ms; toasts enter 8px up over 200ms.
- `prefers-reduced-motion: reduce`: all CSS animation/transition durations collapse to 0.01ms, and Svelte JS transitions (`fly`/`fade`) use duration 0 via `motionMs()`.

## 5. Components

- **Title bar** — Show the current tool and edition in a draggable breadcrumb bar. Keep native window actions at the right on desktop.
- **Sidebar** — Give the current tool a raised row and `aria-current="page"`. Nest edition buttons below it with `aria-pressed`. Keep Settings and theme controls at the bottom. Retain accessible names and tooltips in icon-only mode.
- **Editor** — The profile picker and binding count belong to the editor. Confirm rebinding. Preserve the draft across tool and edition changes. Show invalid server rows automatically and keep the other rows compact. Allow saving the draft as a new profile for the current directory. Canceling Save as keeps the previous edits.
- **Destinations** — Derive each inline path from the draft and the selected adapter. Distinguish missing settings from unsupported settings. Show actual write and rollback results above the editor. The project history lists retained snapshots with only the latest eligible for undo.
- **Action bar** — Offer save and discard during editing. After saving, offer Apply and Apply & launch. Both paths show the affected profile. Ctrl/Cmd + S saves the draft.
- **Pills**: status and metadata only. Accent pills carry active/bound (e.g. "this directory", "used in this directory"); neutral pills carry counts, env names, and skills.
- **Segmented control** (`.seg`): spring-driven thumb; used for appearance, language and MCP transport. Buttons carry `aria-pressed`.
- **Switch** (`.switch`): checkbox styled as track + thumb, the whole label is the hit target with a minimum 24px height; used for the provider override. The checked thumb uses `--c-surface` so it stays distinct from the accent track in both themes.
- **Dialogs** (`Modal`, `ConfirmDialog`): fixed header, scrollable body, sticky footer user actions. Focus moves to `[data-autofocus]` (the first field, or the safe choice in destructive confirmations), stays trapped, and returns to the trigger or the next input on close. The backdrop closes on a press that starts on it; Escape behaves like close. While open, every background sibling along the ancestor chain is marked `inert` (toasts stay visible and announced, but their controls are not interactive). While an async action is `busy`, the dialog exposes `aria-busy`, disables close/cancel, and ignores Escape and backdrop presses.
  - Unsaved edits are guarded: closing asks "Discard changes?" inside the same dialog; Escape cancels the confirmation and restores focus.
  - Form validation reports errors inline below each invalid field (`aria-invalid` + `aria-describedby`), focuses the first invalid field, and shows a top summary when more than one field is invalid. Server errors appear in a focused alert banner.
  - Destructive actions always confirm first, with the safe choice focused by default. “Undo last apply” is confirmed with the snapshot details; server removal and discarding edits require confirmation.
- **Settings dialog** (`SettingsDialog`, 560px): grouped rows inside a hairline card. `Appearance` holds the theme segmented control (Light / Dark) and language segmented control (EN / 中文, endonyms only); `Configuration` shows the config file path and current directory, each with a copy button. Changes apply immediately and persist; opening focuses the active theme option; close via Done, Esc, backdrop or ×.
- **Toasts**: bottom left on desktop and at the top in narrow windows, transient confirmations (bound, unbound, saved, deleted, copied) in a polite live region, auto-dismissed after ~4s (errors ~8s), dismissible. Auto-dismiss pauses while the pointer or keyboard focus rests on a toast. While a dialog is open, toasts stay visible and announced but their controls are non-interactive.
- **Key-value rows**: 110–140px label column, monospace value column, hairline separators. User paths read `~/…`, project paths read `./…` relative to the current directory, with a copy button beside each value.
- **Empty states** — When no profile is bound, show a new profile form and allow choosing any existing profile. Empty server lists retain the Add server button.

## 6. Accessibility

- Visible 2px accent focus ring with 2px offset on every interactive element; inputs use border + soft ring on focus.
- Text contrast meets WCAG AA in both themes, including `--c-ink-3` and status colors on `--c-surface-2`, and control boundaries meet 3:1 via `--c-control-edge`.
- Semantic roles: `role="tablist"`, `role="tab"`, `aria-selected`, `aria-controls`, `role="tabpanel"`, `aria-current`, `aria-label`, `role="switch"`, `role="dialog"` + `aria-modal` with `aria-labelledby`.
- Dialogs trap Tab/Shift+Tab, focus the intended control on open, restore focus on close, and mark the rest of the page `inert` so the background is never reachable by keyboard or assistive tech while open.
- Navigation uses hash history (`#products/<id>/<edition>`; `#products` and `#products/<id>` remain valid as defaults): Back/Forward work, tool and edition selection is deep-linkable, and focus moves to `<main>` on every navigation including Back/Forward.
- Theme choice persists in `localStorage` under `cove.theme`; the inline boot script applies both theme and locale before first paint to avoid a flash. Default follows `prefers-color-scheme` and the system language.
- All interface copy lives in `src/lib/i18n.svelte.ts` (English + 简体中文, with `.one` / `.other` plural forms). The preference persists under `cove.locale`, defaults to the system language, updates `<html lang>`, and the boot script applies it before first paint. English is the source dictionary and the language e2e selectors assume. The sans stack includes CJK fallbacks (Microsoft YaHei UI, PingFang SC) for Chinese text.
