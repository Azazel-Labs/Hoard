/// <reference lib="webworker" />
// The online demo's server: a service worker that answers the portal's /api requests from a recording of a real
// hoardd filled with CC0 art (scripts/demo-site.mts). A request recorded as it is gets what the server said. A search
// is worked out here over the recorded library, as the server would, near enough. Anything that would change the
// library is turned down: nothing is saved.
import { requestKey, type DemoAsset, type DemoIndex, type Recorded } from './key'

declare const self: ServiceWorkerGlobalScope

/** Where the demo is served from (sw.js sits at its top), and its recording. */
const BASE = new URL('./', self.location.href)
const DATA = new URL('demo/', BASE)

interface Data {
  manifest: Record<string, Recorded>
  /** The first recorded key for each path, for a request whose query wasn't recorded. */
  byPath: Map<string, string>
  index: DemoIndex
  supporting: Set<string>
  byId: Map<string, DemoAsset>
  /** A file's clips after its first by path, which browsing stacks on the first's tile (`LATER_TAKE` in the server's
   *  search). Recordings list them among the supporting files; they're told apart here. */
  laterTakes: Set<string>
}

let loading: Promise<Data> | null = null

function data(): Promise<Data> {
  loading ??= (async () => {
    const [manifest, index] = await Promise.all([
      fetch(new URL('manifest.json', DATA)).then((r) => r.json() as Promise<Record<string, Recorded>>),
      fetch(new URL('index.json', DATA)).then((r) => r.json() as Promise<DemoIndex>),
    ])
    const byPath = new Map<string, string>()
    for (const key of Object.keys(manifest)) {
      const path = key.split('?')[0]
      // The one without a query wins: it's the plainest answer.
      if (!byPath.has(path) || key === path) byPath.set(path, key)
    }
    // A search lists a take with how many its file has, at `<file>@<take>.glb`: its file is the path before the `@`.
    const fileOf = (a: DemoAsset) => (a.takes ?? 0) >= 2 && a.path.includes('@') ? `${a.pack_id}/${a.path.slice(0, a.path.lastIndexOf('@'))}` : null
    const firstTake = new Map<string, DemoAsset>()
    for (const a of index.assets) {
      const file = fileOf(a)
      if (!file) continue
      const first = firstTake.get(file)
      if (!first || a.path < first.path) firstTake.set(file, a)
    }
    const laterTakes = new Set(index.assets.filter((a) => fileOf(a) && firstTake.get(fileOf(a)!) !== a).map((a) => a.id))
    return {
      manifest, byPath, index, supporting: new Set(index.supporting), byId: new Map(index.assets.map((a) => [a.id, a])), laterTakes,
    }
  })().catch((e) => {
    loading = null
    throw e
  })
  return loading
}

self.addEventListener('install', (e) => {
  e.waitUntil(self.skipWaiting())
})
self.addEventListener('activate', (e) => {
  e.waitUntil(self.clients.claim())
})

self.addEventListener('fetch', (e) => {
  const url = new URL(e.request.url)
  if (url.origin !== self.location.origin) return
  // The portal asks at the site's top (/api/...), outside the folder the demo is served from.
  let path = url.pathname
  if (path.startsWith(`${BASE.pathname}api/`)) path = path.slice(BASE.pathname.length - 1)
  if (!path.startsWith('/api/')) return
  e.respondWith(answer(e.request, new URL(path + url.search, url.origin)))
})

function json(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } })
}

async function answer(req: Request, url: URL): Promise<Response> {
  if (req.method !== 'GET' && req.method !== 'HEAD') {
    // What the portal sends on its own, unasked (what's been used, thumbnails its 3D viewer drew), is let go quietly.
    if (url.pathname === '/api/usage' || /^\/api\/assets\/[^/]+\/thumb$/.test(url.pathname)) return new Response(null, { status: 204 })
    return json({ error: "This is a demo: changes aren't saved." }, 403)
  }
  let d: Data
  try {
    d = await data()
  } catch {
    return json({ error: "The demo's library didn't load." }, 503)
  }
  const download = url.searchParams.has('download')
  const exact = d.manifest[requestKey(url)]
  if (exact) return serve(req, exact, download, url)
  if (url.pathname === '/api/assets') return json(search(d, url.searchParams))
  const near = d.byPath.get(url.pathname)
  if (near) return serve(req, d.manifest[near], download, url)
  return json({ error: "That isn't in the demo. Run your own Hoard to try it." }, 404)
}

const EXT: Record<string, string> = {
  'application/json': 'json', 'image/png': 'png', 'image/jpeg': 'jpg', 'image/webp': 'webp', 'audio/ogg': 'ogg',
  'audio/mpeg': 'mp3', 'audio/wav': 'wav', 'model/gltf-binary': 'glb', 'model/gltf+json': 'gltf', 'font/ttf': 'ttf',
}

async function serve(req: Request, rec: Recorded, download: boolean, url: URL): Promise<Response> {
  const res = await fetch(new URL(`f/${rec.f}`, DATA))
  if (!res.ok) return json({ error: "That file of the demo didn't load." }, 502)
  const headers = new Headers({ 'Content-Type': rec.t, 'Accept-Ranges': 'bytes' })
  if (download) {
    const name = decodeURIComponent(url.pathname.split('/').at(-2) ?? 'file')
    headers.set('Content-Disposition', `attachment; filename="${name}.${EXT[rec.t.split(';')[0]] ?? 'bin'}"`)
  }
  const range = req.headers.get('Range')?.match(/^bytes=(\d*)-(\d*)$/)
  if (!range || rec.s !== 200) {
    return new Response(req.method === 'HEAD' ? null : res.body, { status: rec.s, headers })
  }
  const body = await res.arrayBuffer()
  const size = body.byteLength
  let start = range[1] ? Number(range[1]) : size - Number(range[2])
  let end = range[1] && range[2] ? Number(range[2]) : size - 1
  start = Math.max(0, start)
  end = Math.min(end, size - 1)
  if (start > end) {
    headers.set('Content-Range', `bytes */${size}`)
    return new Response(null, { status: 416, headers })
  }
  headers.set('Content-Range', `bytes ${start}-${end}/${size}`)
  return new Response(req.method === 'HEAD' ? null : body.slice(start, end + 1), { status: 206, headers })
}

// ---- Search, worked out over the recorded library ----

interface Word {
  text: string
  not: boolean
  pack: boolean
}

/** The search text as the server reads it: groups of words joined by `|` or `or`, any group matching. */
function parse(q: string): Word[][] {
  const groups: Word[][] = [[]]
  const re = /(-?)(pack:)?(?:"([^"]*)"?|([^\s"|]+))|(\|)/giy
  let i = 0
  while (i < q.length) {
    while (i < q.length && /\s/.test(q[i])) i++
    if (i >= q.length) break
    re.lastIndex = i
    const m = re.exec(q)
    if (!m) {
      i++
      continue
    }
    i = re.lastIndex
    const text = (m[3] ?? m[4] ?? '').toLowerCase()
    if (m[5] || (!m[1] && !m[2] && m[4] && text === 'or')) {
      groups.push([])
      continue
    }
    if (!/[\p{L}\p{N}]/u.test(text)) continue
    groups.at(-1)!.push({ text, not: !!m[1], pack: !!m[2] })
  }
  return groups.filter((g) => g.length)
}

/** How well an asset matches one word: 0 for not at all, more for a better place (its name, then its tags). */
function wordScore(a: DemoAsset, w: Word): number {
  const t = w.text
  if (w.pack) return a.pack_name.toLowerCase().includes(t) ? 1 : 0
  const name = a.name.toLowerCase()
  let s = 0
  if (name === t) s = 8
  else if (new RegExp(`(^|[^\\p{L}\\p{N}])${t.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}`, 'u').test(name)) s = 5
  else if (name.includes(t)) s = 3
  for (const { tag } of a.tags) {
    if (tag === t || tag.endsWith(`:${t}`) || tag.endsWith(`/${t}`)) s = Math.max(s, 4)
    else if (tag.includes(t)) s = Math.max(s, 2)
  }
  if (s) return s
  const rest = [a.path, a.pack_name, a.category, a.description, a.source_description, a.ai_description]
  return rest.some((f) => f?.toLowerCase().includes(t)) ? 1 : 0
}

function textScore(a: DemoAsset, groups: Word[][]): number {
  let best = 0
  for (const g of groups) {
    let sum = 0
    let ok = true
    for (const w of g) {
      const s = wordScore(a, w)
      if (w.not ? s > 0 : s === 0) {
        ok = false
        break
      }
      sum += w.not ? 0 : s
    }
    if (ok) best = Math.max(best, sum || 1)
  }
  return best
}

function rgb(hex: string): [number, number, number] {
  const n = parseInt(hex.replace('#', ''), 16)
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255]
}

/** How much of an asset's thumbnail is near `hex`. */
function colorScore(a: DemoAsset, hex: string): number {
  const [r, g, b] = rgb(hex)
  let s = 0
  for (const w of a.palette ?? []) {
    const [r2, g2, b2] = rgb(w.hex)
    const d = Math.hypot(r - r2, g - g2, b - b2)
    if (d < 80) s += w.share * (1 - d / 80)
  }
  return s
}

const SORT_UP: Record<string, boolean> = { created: false, updated: false, name: true, size: false, rating: false }
const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' })

function compare(by: string, a: DemoAsset, b: DemoAsset): number {
  switch (by) {
    case 'name': return collator.compare(a.name, b.name)
    case 'size': return a.size - b.size
    case 'rating': return (a.rating ?? 0) - (b.rating ?? 0)
    case 'updated': return a.updated_at.localeCompare(b.updated_at)
    default: return a.created_at.localeCompare(b.created_at)
  }
}

function facet(counts: Map<string, number>): { value: string; count: number }[] {
  return [...counts].map(([value, count]) => ({ value, count })).sort((a, b) => b.count - a.count || (a.value < b.value ? -1 : 1))
}

function search(d: Data, p: URLSearchParams) {
  const empty = { items: [], total: 0, kinds: [], tags: [], supporting_hidden: 0, takes_hidden: 0 }
  // Nothing in the demo is archived, in a collection, unit or project, a favorite, or a sound made into the microphone.
  for (const k of ['collection', 'unit', 'roles', 'project', 'archived', 'favorites', 'imitation']) if (p.get(k) && p.get(k) !== 'false') return empty
  const limit = Math.min(Number(p.get('limit') ?? 60) || 60, 500)
  const offset = Number(p.get('offset') ?? 0) || 0
  // One kind, or several a comma apart (the mesh explorer's `model,animation`), as the server reads it.
  const asked = (p.get('kind') ?? '').split(',').map((k) => k.trim()).filter(Boolean)
  const tags = (p.get('tags') ?? '').split(',').filter(Boolean)
  const pack = p.get('pack')
  const folder = pack ? p.get('folder') : null
  const q = (p.get('q') ?? '').trim()
  const groups = parse(q)
  const hide = p.get('hide_supporting') === 'true'
  const ratingMin = Number(p.get('rating_min') ?? 0)
  const reviewed = p.get('reviewed')
  const similar = p.get('similar')
  const color = p.get('color')
  const bpmMin = p.has('bpm_min') ? Number(p.get('bpm_min')) : null
  const bpmMax = p.has('bpm_max') ? Number(p.get('bpm_max')) : null

  const score = new Map<string, number>()
  let pool = d.index.assets
  if (similar) {
    const ids = d.index.similar[similar] ?? []
    ids.forEach((id, i) => score.set(id, ids.length - i))
    pool = ids.map((id) => d.byId.get(id)).filter((a): a is DemoAsset => !!a)
  }
  const browsing = folder !== null && !groups.length
  const kinds = new Map<string, number>()
  const folders = new Map<string, number>()
  const found: DemoAsset[] = []
  let hidden = 0
  let takesHidden = 0
  for (const a of pool) {
    if (pack && a.pack_id !== pack) continue
    if (tags.some((t) => !a.tags.some((x) => x.tag === t || x.tag.startsWith(`${t}/`)))) continue
    if (ratingMin && (a.rating ?? 0) < ratingMin) continue
    if (reviewed === 'true' && !a.reviewed_at) continue
    if (reviewed === 'false' && a.reviewed_at) continue
    if (bpmMin !== null || bpmMax !== null) {
      const bpm = Number(a.meta?.bpm ?? a.meta?.tempo ?? NaN)
      if (!(bpm >= (bpmMin ?? 0) && bpm <= (bpmMax ?? Infinity))) continue
    }
    let rest = a.path
    if (folder) {
      if (!a.path.startsWith(`${folder}/`)) continue
      rest = a.path.slice(folder.length + 1)
    }
    if (groups.length) {
      const s = textScore(a, groups)
      if (!s) continue
      score.set(a.id, (score.get(a.id) ?? 0) + s)
    }
    if (color) {
      const s = colorScore(a, color)
      if (s < 0.05) continue
      score.set(a.id, s)
    }
    const ofKind = !asked.length || asked.includes(a.kind)
    // Browsing stacks a file's clips on its first; words find each.
    const later = d.laterTakes.has(a.id)
    const stacked = hide && later && !groups.length
    const supports = stacked || (hide && !later && d.supporting.has(a.id))
    const slash = browsing ? rest.indexOf('/') : -1
    if (slash >= 0) {
      if (ofKind && !supports) folders.set(rest.slice(0, slash), (folders.get(rest.slice(0, slash)) ?? 0) + 1)
      continue
    }
    if (supports) {
      if (ofKind && stacked) takesHidden++
      else if (ofKind) hidden++
      continue
    }
    kinds.set(a.kind, (kinds.get(a.kind) ?? 0) + 1)
    if (ofKind) found.push(a)
  }

  const [by, way] = (p.get('sort') ?? '').split(':')
  const ranked = !!(groups.length || similar || color)
  if (Object.hasOwn(SORT_UP, by)) {
    const up = way ? way === 'asc' : SORT_UP[by]
    found.sort((a, b) => (up ? 1 : -1) * compare(by, a, b) || collator.compare(a.name, b.name))
  } else if (ranked) {
    found.sort((a, b) => (score.get(b.id) ?? 0) - (score.get(a.id) ?? 0) || collator.compare(a.name, b.name))
  } else {
    found.sort((a, b) => -compare('created', a, b) || collator.compare(a.name, b.name))
  }

  const tagCounts = new Map<string, number>()
  if (p.get('facets') !== 'false') {
    for (const a of found) for (const { tag } of a.tags) if (!tag.startsWith('set:')) tagCounts.set(tag, (tagCounts.get(tag) ?? 0) + 1)
  }
  return {
    items: found.slice(offset, offset + limit),
    total: found.length,
    kinds: facet(kinds),
    tags: facet(tagCounts).slice(0, 60),
    supporting_hidden: hidden,
    takes_hidden: takesHidden,
    ...(browsing && { folders: [...folders].map(([value, count]) => ({ value, count })).sort((a, b) => collator.compare(a.value, b.value)) }),
  }
}
