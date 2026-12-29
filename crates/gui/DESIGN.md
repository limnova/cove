# Cove UI Design System

A calm, precise desktop tool. Warm paper surfaces, one harbor-teal accent, restrained motion. No gradients, glass, or decorative noise.

## 1. Palette

Two themes, one token set. Tokens live in `src/app.css` and switch on `data-theme="dark"`.

| Token | Light | Dark | Use |
|---|---|---|---|
| `--c-bg` | `#F3F1EB` | `#121311` | App background (warm paper) |
| `--c-surface` | `#FBFAF7` | `#1A1B18` | Cards, sidebar |
| `--c-surface-2` | `#EAE6DC` | `#23241F` | Hover, inset chips, tracks |
| `--c-ink` | `#1C1C19` | `#ECE9E0` | Primary text |
| `--c-ink-2` | `#5A574F` | `#AAA69B` | Secondary text |
| `--c-ink-3` | `#8D897D` | `#78746A` | Eyebrows, meta, muted |
| `--c-line` | `#DDD8CA` | `#2C2D27` | Hairline borders, dividers |
| `--c-line-2` | `#CBC5B4` | `#3B3C34` | Hover borders |
| `--c-accent` | `#1F5F6B` | `#7CC4CE` | Active state, links, focus |
| `--c-accent-soft` | `#DFEAEB` | `#1D3236` | Selected surfaces, pills |
| `--c-ok` / `--c-warn` / `--c-danger` | `#2F7A52` / `#A4660D` / `#AF3F31` | `#6BBE8C` / `#D7A152` / `#E07A6B` | Status only |

Rules: accent is for state and focus, never for decoration. Surfaces carry hierarchy through tone and hairlines, not heavy shadows. Shadows are low-opacity and reserved for hover lift and the segmented thumb.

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
- `prefers-reduced-motion: reduce`: all animation/transition durations collapse to 0.01ms.

## 5. Components

- **Sidebar**: brand + wordmark, three nav items with sliding active bar, theme toggle (icon cross-fades), truncated config path footer.
- **Hero card**: current profile name at display size, bound pill, four-stat grid under a hairline.
- **Cards / product tiles**: one accent-free surface, hairline border; interactive tiles lift 2px on hover and press down on click.
- **Pills**: status and metadata only. Accent pills carry active/bound; neutral pills carry counts and env names.
- **Segmented control**: two-state edition switch with spring-driven thumb.
- **Key-value rows**: 110–140px label column, monospace value column, hairline separators.

## 6. Accessibility

- Visible 2px accent focus ring with 2px offset on every interactive element.
- Text contrast meets WCAG AA in both themes (`--c-ink-2` on surfaces ≥ 4.5:1).
- Semantic roles: `role="tablist"`, `role="tab"`, `aria-selected`, `aria-current`, `aria-label`.
- Theme choice persists in `localStorage` under `cove.theme`; default follows `prefers-color-scheme`.
