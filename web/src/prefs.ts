// Per-browser view preferences (tile size, collapsed filter groups…). Stored in localStorage when it's available;
// private windows and locked-down browsers just get the defaults for the session.
import { reactive, watch } from 'vue'

export interface Prefs {
  /** Tile width in px for the library grid. */
  tile: number
  /** Show glTF buffers, .mtl files and other supporting files in the grid. */
  showSupporting: boolean
  /** Filter groups the user collapsed, by namespace. */
  collapsed: string[]
  /** Filter groups the user expanded past the first few values. */
  expanded: string[]
  /** Color theme: follow the system, or always light or dark. */
  theme: 'system' | 'light' | 'dark'
  /** Theme worn when light, by id (see LIGHT_THEMES in theme.ts). */
  lightTheme: string
  /** Theme worn when dark, by id (see DARK_THEMES in theme.ts). */
  darkTheme: string
  /** The detail panel's width as last dragged, in px; null lets it take what the grid leaves. */
  detailWidth: number | null
  /** Open assets over the whole results area, preview large beside the details, instead of in a side panel. */
  detailPage: boolean
  /** The portal's language: `auto` follows the browser, or a code from LANGUAGES in i18n.ts. */
  language: string
  /** Browse a pack folder by folder, as it was on disk, rather than everything in it at once. */
  packFolders: boolean
  /** The packs page's collections folded down to their heading. */
  collectionsFolded: boolean
  /** The import queue folded down to a small pill in the corner. */
  uploadsCollapsed: boolean
  /** The dragon hoard (Settings → General) seen through an arcade screen. */
  hoardArcade: boolean
  /** Settings → Tags lists the most used first, or A to Z. */
  tagSort: 'count' | 'name'
  /** How big the writing is everywhere (Settings → Appearance): it scales the whole page, as zooming would. */
  textSize: 'small' | 'normal' | 'large'
  /** How much room there is around things: the grid, the sidebar, the top bar. */
  density: 'comfortable' | 'compact'
  /** Animations and animated pictures on the tiles play all the time, not only while the pointer is over them. */
  tilesAlwaysMove: boolean
  /** Models' tiles show each one's flat front view (the side set as its front) instead of its thumbnail. */
  modelFronts: boolean
  /** The detail's "Download as" (other formats and sizes) left open, under its Download. */
  downloadAs: boolean
  /** The detail's download section (last in its list) folded down to its heading. */
  downloadFolded: boolean
  /** Parts of the page turned off in Settings → Appearance, by id (see HIDEABLE in AppearancePanel.vue). */
  hidden: string[]
  /** Which top bar these preferences were last brought up to date with (see TOP_BAR). */
  topBar: number
  /** Features still being worked on that this browser tries, by id (see EXPERIMENTS in experiments.ts). */
  experiments: string[]
}

const KEY = 'hoard.prefs'
const DEFAULTS: Prefs = { tile: 156, showSupporting: false, collapsed: ['license', 'format', 'blender'], expanded: [], theme: 'system', lightTheme: 'slate', darkTheme: 'graphite', detailWidth: null, detailPage: false, language: 'auto', packFolders: false, collectionsFolded: false, uploadsCollapsed: false, hoardArcade: true, tagSort: 'count', textSize: 'normal', density: 'comfortable', tilesAlwaysMove: false, modelFronts: false, downloadAs: false, downloadFolded: false, hidden: ['header-theme', 'header-palette'], topBar: 2, experiments: [] }

/** The top bar's second layout left out the light and dark switch and the command palette button (both still in
 *  Settings → Appearance), so preferences kept from before it leave them out once too. */
const TOP_BAR = 2

function load(): Prefs {
  try {
    const raw = localStorage.getItem(KEY)
    if (!raw) return { ...DEFAULTS }
    const kept = JSON.parse(raw) as Partial<Prefs>
    const p = { ...DEFAULTS, ...kept }
    if ((kept.topBar ?? 1) < TOP_BAR) {
      p.hidden = [...new Set([...p.hidden, 'header-theme', 'header-palette'])]
      p.topBar = TOP_BAR
    }
    return p
  } catch {
    return { ...DEFAULTS }
  }
}

export const prefs = reactive<Prefs>(load())

watch(
  prefs,
  (p) => {
    try {
      localStorage.setItem(KEY, JSON.stringify(p))
    } catch {
      // Storage unavailable or full: preferences last until the tab closes.
    }
  },
  { deep: true },
)

/** Whether a part of the page that can be turned off (`tile-names`, `header-mic`…) is on. */
export const shows = (id: string) => !prefs.hidden.includes(id)

export function toggleIn(list: string[], value: string): string[] {
  return list.includes(value) ? list.filter((v) => v !== value) : [...list, value]
}
