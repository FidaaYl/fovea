# Fovea Design System

Fovea's visual identity is designed around one principle: **the image comes first**. Chrome stays calm, neutral, compact, and mathematically aligned so colors and composition are judged accurately.

## Color Tokens

### Obsidian Studio (Dark — Default)
| Token | Hex | Purpose |
|---|---|---|
| `canvas_bg` | `#0E0F12` | Neutral dark image stage |
| `chrome_bg` | `#14161B` | Top toolbar & bottom status bar |
| `panel_bg` | `#17191F` | Filmstrip, Info, and Edit panels |
| `surface_hover` | `#21242C` | Hover states |
| `surface_active` | `#2A2E38` | Pressed / open states |
| `border` | `#262A34` | Hairline 1px panel dividers |
| `text_primary` | `#ECEEF2` | Active labels and headings |
| `text_secondary` | `#A0A7B4` | Toolbar icons, secondary copy |
| `text_muted` | `#686F7D` | Section tags, hints, inactive metadata |
| `accent` | `#E07A47` | Optical copper-amber focal accent |
| `danger` | `#E05252` | Delete actions and error states |
| `success` | `#4CA873` | Confirmation toasts |

### Gallery Paper (Light)
| Token | Hex | Purpose |
|---|---|---|
| `canvas_bg` | `#EAECEF` | Neutral light stage |
| `chrome_bg` | `#F8F9FB` | Top toolbar & bottom status bar |
| `panel_bg` | `#F4F5F8` | Filmstrip, Info, and Edit panels |
| `border` | `#D6DBE3` | Hairline 1px panel dividers |
| `text_primary` | `#16181D` | Active labels and headings |
| `accent` | `#C95F2C` | Accessible high-contrast amber accent |

## Spacing & Geometry
- Base grid: 4 / 8 pt
- Top toolbar: `40px` fixed height with crisp `1px` bottom divider
- Bottom status bar: `24px` fixed height with crisp `1px` top divider
- Right side drawers (Info / Edit): `276px` fixed width
- Corner radii: `4–6px` for controls and thumbnails, `8px` for modals
- Custom vector iconography: `egui::Painter` geometric primitives with consistent `1.25–1.8px` stroke weights

## Typography
- Proportional UI body: `12.5px`
- Buttons & controls: `12px`
- Monospace telemetry (zoom %, dimensions, shortcuts, timestamps): `10.5–11.5px`
- Section labels: `10px` uppercase bold muted
