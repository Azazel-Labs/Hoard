// What's new in Hoard: a short list of things recent releases added, each pointed out with a glinting gold pip where
// it lives until it's been seen (used, dismissed from its pip, or gone to from the tray), and gathered in the top
// bar's "N new" tray.
// What's been seen is kept with the account (so a new browser doesn't point it all out again), and in this browser
// for guests. Only what this account may use is pointed out: an admin's settings never glint for anyone else.
import { computed, reactive, ref, watch } from 'vue'
import { api, type Role } from './api'
import { auth, may } from './auth'
import { t } from './i18n'
import { toast } from './ui'

/** Where a new thing lives: a page of Settings, the library (showing one kind of asset, or with its search box
 *  ready to type in), or the packs list. */
export type NewPlace = { settings: string } | { library: { kind?: string; search?: true } } | { packs: true }

export interface NewThing {
  /** Kept in each account's record of what it's seen: short, lowercase, never reused. */
  id: string
  /** When the release that brought it came out (YYYY-MM-DD). It's new for NEW_FOR_DAYS after. */
  date: string
  /** Who can use it: it isn't pointed out to anyone else. */
  need?: Role
  where: NewPlace
  title: () => string
  body: () => string
  /** Where it is, as the tray shows it ("Settings › Appearance"). */
  crumb: () => string[]
}

const settingsCrumb = (page: () => string) => () => [t('settings-title'), page()]

/** Newest first, one current announcement per feature. Followups replace superseded entries with a combined
 *  description and a fresh ID/date; wording corrections or consolidation keep the latest ID/date.
 *  Take things off the end once they're well past NEW_FOR_DAYS. */
export const NEWS: NewThing[] = [
  {
    id: 'vertex-colors', date: '2026-12-29', where: { library: { kind: 'model' } },
    title: () => t('news-vertex-colors-title'), body: () => t('news-vertex-colors-body'),
    crumb: () => [t('app-library')],
  },
  {
    id: 'unreal-cache', date: '2026-12-18', need: 'admin', where: { settings: 'adding' },
    title: () => t('news-unreal-cache-title'), body: () => t('news-unreal-cache-body'),
    crumb: settingsCrumb(() => t('settings-page-adding')),
  },
  {
    id: 'motion-2d', date: '2026-12-18', need: 'edit', where: { library: { kind: 'animation' } },
    title: () => t('news-motion-2d-title'), body: () => t('news-motion-2d-body'),
    crumb: () => [t('app-library')],
  },
  {
    id: 'kiwicat-options', date: '2026-12-15', where: { library: { kind: 'model' } },
    title: () => t('news-kiwicat-options-title'), body: () => t('news-kiwicat-options-body'),
    crumb: () => [t('app-library')],
  },
  {
    id: 'spine-skel', date: '2026-12-14', where: { library: { kind: 'animation' } },
    title: () => t('news-spine-skel-title'), body: () => t('news-spine-skel-body'),
    crumb: () => [t('app-library')],
  },
  {
    id: 'unknown-materials', date: '2026-12-09', where: { library: { kind: 'model', search: true } },
    title: () => t('news-unknown-materials-title'), body: () => t('news-unknown-materials-body'),
    crumb: () => [t('app-library')],
  },
  {
    id: 'db-log-limit', date: '2026-12-09', need: 'admin', where: { settings: 'performance' },
    title: () => t('news-db-log-limit-title'), body: () => t('news-db-log-limit-body'),
    crumb: settingsCrumb(() => t('settings-page-performance')),
  },
  {
    id: 'workers-free-memory', date: '2026-12-09', need: 'admin', where: { settings: 'performance' },
    title: () => t('news-workers-free-memory-title'), body: () => t('news-workers-free-memory-body'),
    crumb: settingsCrumb(() => t('settings-page-performance')),
  },
  {
    id: 'cache-limit', date: '2026-12-08', need: 'admin', where: { settings: 'performance' },
    title: () => t('news-cache-limit-title'), body: () => t('news-cache-limit-body'),
    crumb: settingsCrumb(() => t('settings-page-performance')),
  },
  {
    id: 'pieces', date: '2026-12-07', where: { library: { kind: 'model' } },
    title: () => t('news-pieces-title'), body: () => t('news-pieces-body'),
    crumb: () => [t('app-library')],
  },
  {
    id: 'fab-licenses', date: '2026-12-07', where: { packs: true },
    title: () => t('news-fab-licenses-title'), body: () => t('news-fab-licenses-body'),
    crumb: () => [t('app-packs')],
  },
  {
    id: 'unreal-materials', date: '2026-12-06', where: { library: { kind: 'model' } },
    title: () => t('news-unreal-materials-title'), body: () => t('news-unreal-materials-body'),
    crumb: () => [t('app-library')],
  },
  {
    id: 'unreal-project', date: '2026-12-06', need: 'admin', where: { settings: 'tools' },
    title: () => t('news-unreal-project-title'), body: () => t('news-unreal-project-body'),
    crumb: settingsCrumb(() => t('settings-page-tools')),
  },
  {
    id: 'songs', date: '2026-12-06', where: { library: { kind: 'audio' } },
    title: () => t('news-songs-title'), body: () => t('news-songs-body'),
    crumb: () => [t('app-library')],
  },
  {
    id: 'download-fold', date: '2026-12-06', where: { library: {} },
    title: () => t('news-download-fold-title'), body: () => t('news-download-fold-body'),
    crumb: () => [t('app-library')],
  },
  {
    id: 'placement', date: '2026-12-06', where: { library: { kind: 'model' } },
    title: () => t('news-placement-title'), body: () => t('news-placement-body'),
    crumb: () => [t('app-library')],
  },
  {
    id: 'observations', date: '2026-12-06', where: { library: {} },
    title: () => t('news-observations-title'), body: () => t('news-observations-body'),
    crumb: () => [t('app-library')],
  },
  {
    id: 'tile-spin', date: '2026-12-06', where: { settings: 'experimental' },
    title: () => t('news-tile-spin-title'), body: () => t('news-tile-spin-body'),
    crumb: settingsCrumb(() => t('settings-page-experimental')),
  },
  {
    id: 'pack-cards', date: '2026-12-06', where: { packs: true },
    title: () => t('news-pack-cards-title'), body: () => t('news-pack-cards-body'),
    crumb: () => [t('app-packs')],
  },
  {
    id: 'quiet-tags', date: '2026-12-06', where: { library: {} },
    title: () => t('news-quiet-tags-title'), body: () => t('news-quiet-tags-body'),
    crumb: () => [t('app-library')],
  },
  {
    id: 'take-stacks', date: '2026-12-06', where: { library: { kind: 'animation' } },
    title: () => t('news-take-stacks-title'), body: () => t('news-take-stacks-body'),
    crumb: () => [t('app-library')],
  },
  {
    id: 'tidier-screen', date: '2026-12-06', where: { library: {} },
    title: () => t('news-tidier-title'), body: () => t('news-tidier-body'),
    crumb: () => [t('app-library')],
  },
  {
    id: 'measured-views', date: '2026-12-05', where: { library: { kind: 'model' } },
    title: () => t('news-measured-views-title'), body: () => t('news-measured-views-body'),
    crumb: () => [t('app-library')],
  },
  {
    id: 'model-fronts', date: '2026-12-05', where: { library: { kind: 'model' } },
    title: () => t('news-model-fronts-title'), body: () => t('news-model-fronts-body'),
    crumb: () => [t('app-library')],
  },
  {
    id: 'quicky-access', date: '2026-12-04', where: { settings: 'account' },
    title: () => t('news-quicky-access-title'), body: () => t('news-quicky-access-body'),
    crumb: settingsCrumb(() => t('settings-page-account')),
  },
  {
    id: 'hoardignore', date: '2026-12-04', where: { packs: true },
    title: () => t('news-hoardignore-title'), body: () => t('news-hoardignore-body'),
    crumb: () => [t('app-packs')],
  },
  ...(import.meta.env.MODE === 'demo' ? [] : [{
    id: 'store-import', date: '2026-12-01', need: 'admin', where: { settings: 'adding' },
    title: () => t('news-store-import-title'), body: () => t('news-store-import-body'),
    crumb: settingsCrumb(() => t('settings-page-adding')),
  } satisfies NewThing]),
  {
    id: 'explorer-navigation', date: '2026-12-01', where: { library: { kind: 'model' } },
    title: () => t('news-explorer-navigation-title'), body: () => t('news-explorer-navigation-body'),
    crumb: () => [t('app-library')],
  },
  {
    id: 'explorer-far', date: '2026-11-30', where: { library: { kind: 'model' } },
    title: () => t('news-explorer-far-title'), body: () => t('news-explorer-far-body'),
    crumb: () => [t('app-library')],
  },
  {
    id: 'experiments', date: '2026-11-25', where: { settings: 'experimental' },
    title: () => t('news-experiments-title'), body: () => t('news-experiments-body'),
    crumb: settingsCrumb(() => t('settings-page-experimental')),
  },
  {
    id: 'pack-covers', date: '2026-11-24', where: { packs: true },
    title: () => t('news-pack-covers-title'), body: () => t('news-pack-covers-body'),
    crumb: () => [t('app-packs')],
  },
  {
    id: 'models-read', date: '2026-11-24', where: { library: { kind: 'model' } },
    title: () => t('news-models-read-title'), body: () => t('news-models-read-body'),
    crumb: () => [t('app-library')],
  },
  {
    id: 'mesh-explorer', date: '2026-11-24', where: { library: { kind: 'model' } },
    title: () => t('news-mesh-explorer-title'), body: () => t('news-mesh-explorer-body'),
    crumb: () => [t('app-library')],
  },
  {
    id: 'tag-lookalikes', date: '2026-11-24', need: 'edit', where: { settings: 'tags' },
    title: () => t('news-tag-lookalikes-title'), body: () => t('news-tag-lookalikes-body'),
    crumb: settingsCrumb(() => t('settings-page-tags')),
  },
  {
    id: 'mcp-everything', date: '2026-11-23', where: { settings: 'account' },
    title: () => t('news-mcp-everything-title'), body: () => t('news-mcp-everything-body'),
    crumb: settingsCrumb(() => t('settings-page-account')),
  },
  {
    id: 'themes-20', date: '2026-11-22', where: { settings: 'appearance' },
    title: () => t('news-themes-title'), body: () => t('news-themes-body'),
    crumb: settingsCrumb(() => t('settings-page-appearance')),
  },
  {
    id: 'tiles-move', date: '2026-11-22', where: { settings: 'appearance' },
    title: () => t('news-tiles-move-title'), body: () => t('news-tiles-move-body'),
    crumb: settingsCrumb(() => t('settings-page-appearance')),
  },
  {
    id: 'motion-trails', date: '2026-11-22', where: { library: { kind: 'animation' } },
    title: () => t('news-motion-trails-title'), body: () => t('news-motion-trails-body'),
    crumb: () => [t('app-library')],
  },
  {
    id: 'tags-under', date: '2026-11-22', where: { library: { search: true } },
    title: () => t('news-tags-under-title'), body: () => t('news-tags-under-body'),
    crumb: () => [t('app-library')],
  },
  {
    id: 'motion-fps', date: '2026-11-22', need: 'admin', where: { settings: 'performance' },
    title: () => t('news-motion-fps-title'), body: () => t('news-motion-fps-body'),
    crumb: settingsCrumb(() => t('settings-page-performance')),
  },
  {
    id: 'text-size', date: '2026-11-21', where: { settings: 'appearance' },
    title: () => t('news-text-size-title'), body: () => t('news-text-size-body'),
    crumb: settingsCrumb(() => t('settings-page-appearance')),
  },
  {
    id: 'tag-tree', date: '2026-11-21', need: 'edit', where: { settings: 'tags' },
    title: () => t('news-tag-tree-title'), body: () => t('news-tag-tree-body'),
    crumb: settingsCrumb(() => t('settings-page-tags')),
  },
  {
    id: 'bulk-edit', date: '2026-11-21', need: 'edit', where: { library: {} },
    title: () => t('news-bulk-edit-title'), body: () => t('news-bulk-edit-body'),
    crumb: () => [t('app-library')],
  },
  {
    id: 'backups', date: '2026-11-20', need: 'admin', where: { settings: 'maintenance' },
    title: () => t('news-backups-title'), body: () => t('news-backups-body'),
    crumb: settingsCrumb(() => t('settings-page-maintenance')),
  },
]

/** How long after its release a thing counts as new, and how long the tray keeps what's been seen. */
const NEW_FOR_DAYS = 60
const SEEN_FOR_DAYS = 30
const DAY = 24 * 60 * 60 * 1000

interface NewsRecord {
  /** Each new thing seen, with when (ISO). */
  seen: Record<string, string>
  /** Asked not to have new things pointed out. */
  off: boolean
}

const KEY = 'hoard.news'

function local(): NewsRecord | null {
  try {
    const raw = localStorage.getItem(KEY)
    return raw ? (JSON.parse(raw) as NewsRecord) : null
  } catch {
    return null
  }
}

export const news = reactive<NewsRecord & { loaded: boolean }>({ seen: {}, off: false, loaded: false })
/** The tray is open. */
export const newsTray = ref(false)

function take(r: NewsRecord | null) {
  news.seen = { ...(r?.seen ?? {}) }
  news.off = !!r?.off
}

let account = false
async function load() {
  account = !!auth.status?.signed_in
  news.loaded = false
  if (!account) take(local())
  else {
    try {
      // An account with nothing kept yet starts from what this browser saw.
      take((await api.news()).news ?? local())
    } catch {
      take(local())
    }
  }
  news.loaded = true
}
watch(() => (auth.status ? auth.status.user?.name ?? '' : null), (who) => who !== null && void load(), { immediate: true })

let timer: ReturnType<typeof setTimeout> | undefined
function save() {
  // Only what's still on the list is worth keeping.
  const ids = new Set(NEWS.map((n) => n.id))
  const r: NewsRecord = { seen: Object.fromEntries(Object.entries(news.seen).filter(([id]) => ids.has(id))), off: news.off }
  try {
    localStorage.setItem(KEY, JSON.stringify(r))
  } catch {
    // Storage unavailable: the account still keeps it.
  }
  if (!account) return
  clearTimeout(timer)
  timer = setTimeout(() => void api.setNews(r).catch(() => {}), 500)
}

/** A new thing this account may use, still within its time. */
function mine(n: NewThing, now: number): boolean {
  if (n.need ? !may(n.need) : 'settings' in n.where && !auth.status?.signed_in) return false
  return now - Date.parse(n.date) < NEW_FOR_DAYS * DAY
}

const now = ref(Date.now())
setInterval(() => (now.value = Date.now()), 60 * 60 * 1000)

/** New things still to see, newest first. */
export const unseen = computed(() => (news.loaded ? NEWS.filter((n) => mine(n, now.value) && !news.seen[n.id]) : []))
/** New things seen lately, most recently seen first. */
export const seenLately = computed(() =>
  NEWS.filter((n) => mine(n, now.value) && news.seen[n.id] && now.value - Date.parse(news.seen[n.id]) < SEEN_FOR_DAYS * DAY).sort(
    (a, b) => news.seen[b.id].localeCompare(news.seen[a.id]),
  ),
)
const unseenIds = computed(() => new Set(unseen.value.map((n) => n.id)))

/** Whether to point out this new thing (or new things at all, without an id). */
export function isNew(id: string): boolean {
  return !news.off && unseenIds.value.has(id)
}
/** The new thing with this id. */
export function newThing(id: string): NewThing | undefined {
  return NEWS.find((n) => n.id === id)
}
/** The new things on a page of Settings still to see. */
export function newOnPage(page: string): string[] {
  return unseen.value.filter((n) => 'settings' in n.where && n.where.settings === page).map((n) => n.id)
}

export function markSeen(id: string) {
  if (!unseenIds.value.has(id)) return
  news.seen = { ...news.seen, [id]: new Date().toISOString() }
  save()
}
/** Mark everything new as seen; answers with what was, for Undo. */
export function markAllSeen(): string[] {
  const ids = unseen.value.map((n) => n.id)
  if (!ids.length) return ids
  const when = new Date().toISOString()
  news.seen = { ...news.seen, ...Object.fromEntries(ids.map((id) => [id, when])) }
  save()
  return ids
}
/** Mark everything new as seen, with Undo on the note that says so. */
export function markAllSeenWithUndo() {
  const ids = markAllSeen()
  if (ids.length) toast(t('news-marked-seen', { count: ids.length }), { action: { label: t('ui-undo'), run: () => unsee(ids) } })
}
/** Point these out again (Undo). */
export function unsee(ids: string[]) {
  const seen = { ...news.seen }
  for (const id of ids) delete seen[id]
  news.seen = seen
  save()
}
export function setPointingOut(on: boolean) {
  news.off = !on
  save()
}
