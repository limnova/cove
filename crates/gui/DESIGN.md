# Cove UI Design System

A calm, precise desktop tool. Warm paper surfaces, one harbor-teal accent, restrained motion. No gradients, glass, or decorative noise.

## 1. Palette

Two themes, one token set. Styling is Tailwind CSS 4: runtime tokens are CSS custom properties in `src/app.css` (`:root` / `:root[data-theme="dark"]`) and are exposed to Tailwind via `@theme inline`, giving utilities such as `bg-surface`, `text-ink-2`, `border-line`, `rounded-md`, `shadow-pop`, `ease-spring`, `text-2xs`. Component markup uses those utilities directly; shared primitives (`.card`, `.pill`, `.btn`, `.input`, `.seg`, `.switch`, `.mono`, `.eyebrow`, `.nav-item`, `.rail-item`, `.toast` …) live in `@layer components`. Do not introduce raw colors, fonts or durations outside this token set.

| Token | Light | Dark | Use |
|---|---|---|---|
| `--c-bg` | `#F3F1EB` | `#121311` | App background (warm paper) |
| `--c-surface` | `#FBFAF7` | `#1A1B18` | Cards, sidebar |
| `--c-surface-2` | `#EAE6DC` | `#23241F` | Hover, inset chips, tracks |
| `--c-ink` | `#1C1C19` | `#ECE9E0` | Primary text |
| `--c-ink-2` | `#5A574F` | `#AAA69B` | Secondary text |
| `--c-ink-3` | `#6B675C` | `#928E83` | Eyebrows, meta, muted |
| `--c-line` | `#DDD8CA` | `#2C2D27` | Hairline borders, dividers |
| `--c-line-2` | `#CBC5B4` | `#3B3C34` | Decorative borders, hover tracks |
| `--c-control-line` | `#857F70` | `#747268` | Control boundaries (inputs, ghost buttons, switch track) |
| `--c-accent` | `#1F5F6B` | `#7CC4CE` | Active state, links, focus |
| `--c-accent-soft` | `#DFEAEB` | `#1D3236` | Selected surfaces, pills |
| `--c-on-accent` / `--c-on-danger` | `#FFFFFF` / `#FFFFFF` | `#0D1A1D` / `#1A1210` | Text on filled buttons; checked switch thumb |
| `--c-knob` | `#FFFFFF` | `#E6E2D8` | Switch thumb (unchecked) |
| `--c-scrim` | `rgb(18 19 17 / 42%)` | `rgb(0 0 0 / 55%)` | Dialog backdrop |
| `--c-ok` / `--c-warn` / `--c-danger` | `#2A6F4A` / `#8F5608` / `#A63A2D` | `#6BBE8C` / `#D7A152` / `#E07A6B` | Status only |

Rules: accent is for state and focus, never for decoration. Surfaces carry hierarchy through tone and hairlines, not heavy shadows. Shadows are low-opacity and reserved for hover lift and the segmented thumb. Every text token clears WCAG AA (≥ 4.5:1) on `--c-surface-2` and on `--c-accent-soft` where active rows use `--c-ink-2`; status colors clear AA on `--c-surface-2`. Non-text control boundaries use `--c-control-line`, which clears 3:1 against every surface (WCAG 1.4.11). `color-scheme` follows the theme so native controls and scrollbars match.

## 2. Typography

- **UI**: Instrument Sans Variable — humanist, slightly warm, avoids the usual geometric-sans AI look.
- **Code / paths / eyebrows**: JetBrains Mono Variable.

| Token | Size | Where |
|---|---|---|
| `--text-2xs` | 11px | Eyebrows (with `0.12em` tracking, uppercase) |
| `--text-xs` | 12px | Meta, badges, code chips |
| `--text-sm` | 13px | Labels, secondary rows, links |
| `--text-base` | 14px | Body, nav, list item names |
| `--text-md` | 15px | Lede paragraphs, stat values |
| `--text-lg` | 18px | Empty-state title |
| `--text-xl` | 22px | Brand name |
| `--text-2xl` | 28px | Page titles, detail headers |
| `--text-display` | 34px | Current profile name |

Headings: weight 600, tight tracking (`-0.02em` to `-0.04em`), line-height 1.2. Body line-height 1.55. No text exceeds 34px; hierarchy comes from spacing and weight, not size alone. No UI text goes below `--text-2xs` (11px), and component markup uses the token utilities rather than arbitrary pixel sizes.

## 3. Space, shape, depth

- 4px base grid; common steps: 6, 8, 10, 12, 14, 16, 20, 24, 30, 34.
- Page padding: `34px 40px 48px`; content is fluid up to `1200px`, extending to `1440px` from the `2xl` (1536px) viewport so maximized and fullscreen windows stay balanced. From `1360px` the Overview binds its Bindings and Health sections side by side; from `1440px` master–detail lists widen slightly (Profiles 288px, Products 280px) and the detail pane absorbs the extra width. Below `640px` page headers stack vertically; below `560px` key–value rows stack label over value and Overview product tiles use two columns.
- Sidebar: `228px`, surface background, 1px right hairline.
- Radii: 6px (controls, chips), 10px (cards), 14px (hero / panels), full (pills).
- Borders: 1px `--c-line` for hairlines and dividers; interactive controls (inputs, ghost buttons, switch track) use `--c-control-line` so their boundary clears 3:1. Dashed lines only for "source" footnotes.

## 4. Motion

Timing follows Disney's principles adapted to interfaces: **anticipation** (press-scale before action), **squash & stretch** (scale 0.985 on press, never distorting layout), **follow-through** (spring easing on thumbs and active bars), **staging** (one element moves at a time; content cross-fades on selection), **slow in / slow out** (ease-out for entrances), and **straight ahead / pose to pose** (staggered reveals 35ms apart).

| Token | Value | Meaning |
|---|---|---|
| `--e-out` | `cubic-bezier(0.22, 1, 0.36, 1)` | Entrances, hovers, reveals |
| `--e-in-out` | `cubic-bezier(0.65, 0, 0.35, 1)` | Symmetric moves |
| `--e-spring` | `cubic-bezier(0.34, 1.35, 0.64, 1)` | Selection bars, segmented thumb |
| `--t-fast` | 120ms | Hover, color |
| `--t-base` | 180ms | Card lift, focus |
| `--t-slow` | 280ms | Panel change |

Concrete recipes:

- Press: `transform: scale(0.97–0.985)` at 90ms — the "anticipation" before release.
- Active nav/profile bar: `scaleY(0 → 1)` in 180ms with spring easing, anchored to the item edge.
- Segmented thumb: `translateX` in 260ms spring; content cross-fades over 180ms.
- View change: 10px rise + fade, 240ms ease-out.
- Lists/cards: staggered rise of 10px, 380ms, 35ms per index.
- Hover lift: `translateY(-2px)` with soft shadow, 180ms.
- Dialog: scrim fades 160ms, panel rises 10px over 230ms; toasts enter 8px up over 200ms.
- `prefers-reduced-motion: reduce`: all CSS animation/transition durations collapse to 0.01ms, and Svelte JS transitions (`fly`/`fade`) use duration 0 via `motionMs()`.

## 5. Components

- **Title bar**: brand mark (window icon) + current view name; window controls on desktop only.
- **Sidebar**: brand + wordmark, three nav items with sliding active bar, and a Settings button pinned to the bottom. Below 760px it folds into a horizontal top bar; below 600px nav labels are visually hidden (icons remain, with tooltips and accessible names) so all destinations fit without horizontal overflow.
- **Hero card**: current profile name at display size, bound pill, four-stat grid under a hairline. When nothing is bound, the same card becomes an empty state with one primary next action.
- **Cards / product tiles**: one accent-free surface, hairline border; interactive tiles lift 2px on hover and press down on click. Product tiles deep-link to `#products/<id>`.
- **Pills**: status and metadata only. Accent pills carry active/bound (e.g. "this directory", "used in this directory"); neutral pills carry counts, env names, and skills.
- **Segmented control** (`.seg`): spring-driven thumb; used for product edition and MCP transport. Buttons carry `aria-pressed`.
- **Switch** (`.switch`): checkbox styled as track + thumb, the whole label is the hit target with a minimum 24px height; used for the theme and the provider override. The checked thumb uses `--c-on-accent` so it stays distinct from the accent track in both themes.
- **Dialogs** (`Modal`, `ConfirmDialog`): fixed header, scrollable body, sticky footer user actions. Focus moves to `[data-autofocus]` (the first field, or the safe choice in destructive confirmations), stays trapped, and returns to the trigger on close. The backdrop closes on a press that starts on it; Escape behaves like close. While open, every background sibling along the ancestor chain is marked `inert` (toasts stay visible and announced, but their controls are not interactive). While an async action is `busy`, the dialog exposes `aria-busy`, disables close/cancel, and ignores Escape and backdrop presses.
  - Unsaved edits are guarded: closing asks "Discard changes?" inside the same dialog; Escape cancels the confirmation and restores focus.
  - Form validation reports errors inline below each invalid field (`aria-invalid` + `aria-describedby`), focuses the first invalid field, and shows a top summary when more than one field is invalid. Server errors appear in a focused alert banner.
  - Destructive actions always confirm first, with the safe choice focused by default. “Undo last apply” is confirmed with the snapshot details; a profile that is still bound to directories cannot be deleted and the dialog says why.
- **Settings dialog** (`SettingsDialog`, 560px): grouped rows inside a hairline card. `Appearance` holds the theme segmented control (Light / Dark) and language segmented control (EN / 中文, endonyms only); `Configuration` shows the config file path and current directory, each with a copy button. Changes apply immediately and persist; opening focuses the active theme option; close via Done, Esc, backdrop or ×.
- **Toasts**: bottom-right transient confirmations (bound, unbound, saved, deleted, copied) in a polite live region, auto-dismissed after ~4s (errors ~8s), dismissible. Auto-dismiss pauses while the pointer or keyboard focus rests on a toast. While a dialog is open, toasts stay visible and announced but their controls are non-interactive.
- **Master–detail lists**: sidebar-style card list (`.rail-item`) + detail panel; both lists are vertical tablists with roving tabindex, Arrow/Home/End keys, and a labelled tabpanel.
- **Key-value rows**: 110–140px label column, monospace value column, hairline separators. User paths read `~/…`, project paths read `./…` relative to the current directory, with a copy button beside each value.
- **Empty states**: short explanation plus one primary action (e.g. "No profiles yet" → New profile). Binding entry points only appear when at least one profile exists; Products offers "Create a profile" instead when none do.

## 6. Accessibility

- Visible 2px accent focus ring with 2px offset on every interactive element; inputs use border + soft ring on focus.
- Text contrast meets WCAG AA in both themes, including `--c-ink-3` and status colors on `--c-surface-2`, and control boundaries meet 3:1 via `--c-control-line`.
- Semantic roles: `role="tablist"`, `role="tab"`, `aria-selected`, `aria-controls`, `role="tabpanel"`, `aria-current`, `aria-label`, `role="switch"`, `role="dialog"` + `aria-modal` with `aria-labelledby`.
- Dialogs trap Tab/Shift+Tab, focus the intended control on open, restore focus on close, and mark the rest of the page `inert` so the background is never reachable by keyboard or assistive tech while open.
- Navigation uses hash history (`#overview`, `#profiles`, `#products`, `#products/<id>`): Back/Forward work, product selection is deep-linkable, and focus moves to `<main>` on every navigation including Back/Forward.
- Theme choice persists in `localStorage` under `cove.theme`; the inline boot script applies both theme and locale before first paint to avoid a flash. Default follows `prefers-color-scheme` and the system language.
- All interface copy lives in `src/lib/i18n.svelte.ts` (English + 简体中文, with `.one` / `.other` plural forms). The preference persists under `cove.locale`, defaults to the system language, updates `<html lang>`, and the boot script applies it before first paint. English is the source dictionary and the language e2e selectors assume. The sans stack includes CJK fallbacks (Microsoft YaHei UI, PingFang SC) for Chinese text.
