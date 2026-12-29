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
| `--c-line-2` | `#CBC5B4` | `#3B3C34` | Hover borders |
| `--c-accent` | `#1F5F6B` | `#7CC4CE` | Active state, links, focus |
| `--c-accent-soft` | `#DFEAEB` | `#1D3236` | Selected surfaces, pills |
| `--c-on-accent` / `--c-on-danger` | `#FFFFFF` / `#FFFFFF` | `#0D1A1D` / `#1A1210` | Text on filled buttons |
| `--c-knob` | `#FFFFFF` | `#E6E2D8` | Switch thumb |
| `--c-scrim` | `rgb(18 19 17 / 42%)` | `rgb(0 0 0 / 55%)` | Dialog backdrop |
| `--c-ok` / `--c-warn` / `--c-danger` | `#2A6F4A` / `#8F5608` / `#A63A2D` | `#6BBE8C` / `#D7A152` / `#E07A6B` | Status only |

Rules: accent is for state and focus, never for decoration. Surfaces carry hierarchy through tone and hairlines, not heavy shadows. Shadows are low-opacity and reserved for hover lift and the segmented thumb. Every text token clears WCAG AA (≥ 4.5:1) on `--c-surface-2`, the tightest background it is used on. `color-scheme` follows the theme so native controls and scrollbars match.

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

Headings: weight 600, tight tracking (`-0.02em` to `-0.04em`), line-height 1.2. Body line-height 1.55. No text exceeds 34px; hierarchy comes from spacing and weight, not size alone.

## 3. Space, shape, depth

- 4px base grid; common steps: 6, 8, 10, 12, 14, 16, 20, 24, 30, 34.
- Page padding: `34px 40px 48px`; content max-width `980px`.
- Sidebar: `228px`, surface background, 1px right hairline.
- Radii: 6px (controls, chips), 10px (cards), 14px (hero / panels), full (pills).
- Borders: 1px `--c-line`; divider rows use the same hairline. Dashed lines only for "source" footnotes.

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
- `prefers-reduced-motion: reduce`: all animation/transition durations collapse to 0.01ms.

## 5. Components

- **Title bar**: brand mark (window icon) + current view name; window controls on desktop only.
- **Sidebar**: brand + wordmark, three nav items with sliding active bar, theme switch (`role="switch"`, "Dark theme"), truncated config path footer. Below 760px it folds into a horizontal top bar.
- **Hero card**: current profile name at display size, bound pill, four-stat grid under a hairline. When nothing is bound, the same card becomes an empty state with one primary next action.
- **Cards / product tiles**: one accent-free surface, hairline border; interactive tiles lift 2px on hover and press down on click. Product tiles deep-link to `#products/<id>`.
- **Pills**: status and metadata only. Accent pills carry active/bound (e.g. "this directory", "used in this directory"); neutral pills carry counts and env names.
- **Segmented control** (`.seg`): spring-driven thumb; used for product edition and MCP transport. Buttons carry `aria-pressed`.
- **Switch** (`.switch`): checkbox styled as track + thumb, the whole label is the hit target; used for the theme and the provider override.
- **Dialogs** (`Modal`, `ConfirmDialog`): fixed header, scrollable body, sticky footer user actions. Focus moves to `[data-autofocus]` (the first field, or the safe choice in destructive confirmations), stays trapped, and returns to the trigger on close. The backdrop closes on a press that starts on it; Escape behaves like close.
  - Unsaved edits are guarded: closing asks "Discard changes?" inside the same dialog; Escape cancels the confirmation and restores focus.
  - Destructive actions always confirm first, with the safe choice focused by default; a profile that is still bound to directories cannot be deleted and the dialog says why.
- **Toasts**: bottom-right transient confirmations (bound, unbound, saved, deleted, copied) in a polite live region, auto-dismissed after ~4s, dismissible.
- **Master–detail lists**: sidebar-style card list (`.rail-item`) + detail panel; both lists are vertical tablists with roving tabindex, Arrow/Home/End keys, and a labelled tabpanel.
- **Key-value rows**: 110–140px label column, monospace value column, hairline separators. User paths read `~/…`, project paths read `./…` relative to the current directory, with a copy button beside each value.
- **Empty states**: short explanation plus one primary action (e.g. "No profiles yet" → New profile).

## 6. Accessibility

- Visible 2px accent focus ring with 2px offset on every interactive element; inputs use border + soft ring on focus.
- Text contrast meets WCAG AA in both themes, including `--c-ink-3` and status colors on `--c-surface-2`.
- Semantic roles: `role="tablist"`, `role="tab"`, `aria-selected`, `aria-controls`, `role="tabpanel"`, `aria-current`, `aria-label`, `role="switch"`, `role="dialog"` + `aria-modal` with `aria-labelledby`.
- Dialogs trap Tab/Shift+Tab, focus the intended control on open, and restore focus on close; background page is never reachable by keyboard while open.
- Navigation uses hash history (`#overview`, `#profiles`, `#products`, `#products/<id>`): Back/Forward work, product selection is deep-linkable, and focus moves to `<main>` on navigation.
- Theme choice persists in `localStorage` under `cove.theme`; an inline boot script applies it before first paint to avoid a theme flash. Default follows `prefers-color-scheme`.
