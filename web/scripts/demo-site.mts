// Records the online demo (dist-demo/demo/): a hoardd filled with the CC0 demo library (demo-library.mts), as the
// portal sees it, for the demo's service worker (demo/sw.ts) to answer from on a static site.
//
//   npm run build && npm run build:demo && node scripts/demo-site.mts
//
// Against a hoardd of its own, which serves dist/ for the recording's tour, or HOARD_URL's server (the release's
// container image in CI, which serves its own portal). It records every GET the portal makes while a browser goes
// through the library (each kind, each pack, the Settings pages, every asset opened), and asks the server directly for
// the rest: every asset's record, thumbnail, previews and "More like this", and which files only support others. Bodies
// are kept once each by their hash in demo/f/, filed by request in demo/manifest.json, and the library as the search
// emulation needs it goes in demo/index.json.
import { createHash } from 'node:crypto'
import { existsSync, mkdirSync, rmSync, statSync, readdirSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { chromium, type APIRequestContext, type BrowserContext, type Page } from '@playwright/test'
import { requestKey, type DemoAsset, type DemoIndex, type Recorded } from '../demo/key.ts'
import { fetchArt, fillLibrary, openServer, web } from './demo-library.mts'

const site = join(web, 'dist-demo')
const out = join(site, 'demo')
const files = join(out, 'f')

const manifest: Record<string, Recorded> = {}
let stored = 0
/** What the tour asked for and didn't get yet (a conversion still being made), by key: asked again after it. */
const missed = new Map<string, string>()

const EXT: Record<string, string> = {
  'application/json': 'json', 'image/png': 'png', 'image/jpeg': 'jpg', 'image/webp': 'webp', 'image/svg+xml': 'svg',
  'audio/ogg': 'ogg', 'audio/mpeg': 'mp3', 'audio/wav': 'wav', 'audio/flac': 'flac', 'model/gltf-binary': 'glb',
  'model/gltf+json': 'gltf', 'font/ttf': 'ttf', 'font/otf': 'otf', 'text/plain': 'txt', 'text/markdown': 'md',
}

/** Keep what a request got: its body once by hash, and the request filed under its key. Plain answers, and refusals
 *  such as a conversion that can't be done, which the demo then gives the same way; nothing still being worked on. */
function keep(url: URL, status: number, type: string, body: Buffer): void {
  const refused = status >= 400 && status < 500 && ![401, 404, 408, 429].includes(status)
  if (status !== 200 && !refused) return
  if (refused && manifest[requestKey(url)]?.s === 200) return
  const key = requestKey(url)
  const hash = createHash('sha256').update(body).digest('hex').slice(0, 24)
  const file = `${hash}.${EXT[type.split(';')[0].trim()] ?? 'bin'}`
  const path = join(files, file)
  if (!existsSync(path)) {
    writeFileSync(path, body)
    stored += body.length
  }
  manifest[key] = { f: file, t: type, s: status }
}

async function get(api: APIRequestContext, path: string): Promise<Buffer | null> {
  const res = await api.get(path, { timeout: 120_000 })
  const body = await res.body()
  keep(new URL(path, 'http://x'), res.status(), res.headers()['content-type'] ?? 'application/octet-stream', body)
  return res.ok() ? body : null
}

async function getJson<T>(api: APIRequestContext, path: string): Promise<T> {
  const body = await get(api, path)
  if (!body) throw new Error(`${path} failed`)
  return JSON.parse(body.toString('utf8')) as T
}

type Listed = DemoAsset & { has_thumb: boolean; has_motion?: boolean; thumb_rev?: string | null }
type Detail = Listed & { derivatives?: string[]; palette?: { hex: string; share: number }[] }

/** Every asset, as a search lists it (a page at a time). */
async function everything(api: APIRequestContext, extra = ''): Promise<Listed[]> {
  const all: Listed[] = []
  for (let offset = 0; ; offset += 200) {
    const page = (await (await api.get(`/api/assets?sort=name&limit=200&offset=${offset}&facets=false${extra}`)).json()) as { items: Listed[]; total: number }
    all.push(...page.items)
    if (!page.items.length || all.length >= page.total) return all
  }
}

/** What the browser asks for, recorded on its way to the server. */
async function recordContext(ctx: BrowserContext): Promise<void> {
  await ctx.route('**/api/**', async (route) => {
    const req = route.request()
    if (req.method() !== 'GET') return route.continue()
    // The whole file, fresh: a range or a cached copy wouldn't make a body worth keeping.
    const headers = { ...req.headers() }
    for (const h of ['range', 'if-none-match', 'if-modified-since']) delete headers[h]
    try {
      const res = await route.fetch({ headers, timeout: 120_000 })
      const body = await res.body()
      const url = new URL(req.url())
      keep(url, res.status(), res.headers()['content-type'] ?? 'application/octet-stream', body)
      if (res.status() === 202 || res.status() >= 500) missed.set(requestKey(url), url.pathname + url.search)
      await route.fulfill({ response: res, body })
    } catch {
      const url = new URL(req.url())
      missed.set(requestKey(url), url.pathname + url.search)
      await route.abort().catch(() => {})
    }
  })
}

async function settled(page: Page, ms = 1500): Promise<void> {
  await page.waitForLoadState('networkidle', { timeout: 30_000 }).catch(() => {})
  await page.waitForTimeout(ms)
  await page.waitForLoadState('networkidle', { timeout: 30_000 }).catch(() => {})
}

const panel = (page: Page) => page.getByRole('complementary', { name: 'Asset details' })

async function tour(ctx: BrowserContext, assets: Listed[], packs: { id: string; name: string }[], kinds: string[]): Promise<void> {
  const page = await ctx.newPage()
  const visit = async (path: string, ms?: number) => {
    await page.goto(path)
    await settled(page, ms)
  }
  // The library as it opens, each kind, each pack, and the views beside it.
  for (const path of ['/', '/?sort=name', '/#packs', '/#archive']) await visit(path)
  for (const k of kinds) await visit(`/?kind=${k}`)
  for (const p of packs) await visit(`/?pack=${p.id}&pack_name=${encodeURIComponent(p.name)}&folder=`)
  const pages = ['appearance', 'dragon', 'library', 'copies', 'tags', 'store-files', 'locations', 'tools', 'ai', 'search', 'adding',
    'downloads', 'account', 'auth', 'connection', 'performance', 'issues', 'maintenance', 'experimental', 'about']
  for (const s of pages) await visit(`/#settings/${s}`, 500)
  await page.close()

  // Every asset opened beside the grid, a few pages at once.
  let next = 0
  const worker = async () => {
    const p = await ctx.newPage()
    for (let i = next++; i < assets.length; i = next++) {
      const a = assets[i]
      await p.goto(`/?sort=name#asset=${a.id}`)
      await panel(p).waitFor({ timeout: 30_000 }).catch(() => {})
      await settled(p, a.kind === 'model' || a.kind === 'material' ? 3000 : 1000)
      // Materials in the full-screen viewer too, which loads each map at full size.
      if (a.kind === 'material') {
        const open = panel(p).getByRole('button', { name: 'Open the full-screen material viewer' })
        if (await open.count()) {
          await open.click().catch(() => {})
          await settled(p, 2000)
        }
      }
      if ((i + 1) % 25 === 0) console.log(`  opened ${i + 1} of ${assets.length}`)
    }
    await p.close()
  }
  await Promise.all([worker(), worker(), worker(), worker()])
}

/** Ask again for what the tour didn't get, until the server has made it (a few minutes at most). */
async function askAgain(api: APIRequestContext): Promise<void> {
  const deadline = Date.now() + 5 * 60_000
  for (let round = 0; missed.size && Date.now() < deadline; round++) {
    for (const [key, path] of missed) {
      if (manifest[key]?.s === 200) {
        missed.delete(key)
        continue
      }
      const res = await api.get(path, { timeout: 120_000 }).catch(() => null)
      if (!res) continue
      const body = await res.body()
      keep(new URL(path, 'http://x'), res.status(), res.headers()['content-type'] ?? 'application/octet-stream', body)
      if (res.status() !== 202 && res.status() < 500) missed.delete(key)
    }
    if (missed.size) await new Promise((r) => setTimeout(r, 3000))
  }
  for (const path of missed.values()) console.log(`  never got ${path}`)
}

async function main(): Promise<void> {
  if (!existsSync(join(site, 'sw.js'))) throw new Error('run `npm run build:demo` first')
  if (!process.env.HOARD_URL && !existsSync(join(web, 'dist/index.html'))) throw new Error('run `npm run build` first (the tour uses it)')
  await fetchArt()
  rmSync(out, { recursive: true, force: true })
  mkdirSync(files, { recursive: true })
  const server = await openServer()
  const browser = await chromium.launch({ args: ['--use-angle=default', '--ignore-gpu-blocklist'] })
  try {
    console.log(`filling ${server.url}`)
    const api = await fillLibrary(server)
    const version = ((await (await api.get('/api/admin/update')).json()) as { version?: string }).version ?? ''

    // The tour first: models opened in it get thumbnails drawn by the browser, which the records asked for after
    // it then have.
    const packs = (await (await api.get('/api/packs')).json()) as { id: string; name: string }[]
    const first = await everything(api)
    const ctx = await browser.newContext({
      baseURL: server.url,
      storageState: await api.storageState(),
      viewport: { width: 1440, height: 900 },
      colorScheme: 'dark',
    })
    await recordContext(ctx)
    console.log(`touring the portal: ${first.length} assets in ${packs.length} packs`)
    await tour(ctx, first, packs, [...new Set(first.map((a) => a.kind))])
    await ctx.close()
    await askAgain(api)

    console.log('asking for every asset')
    const assets = await everything(api)
    const shown = new Set((await everything(api, '&hide_supporting=true')).map((a) => a.id))
    const similar: Record<string, string[]> = {}
    const index: DemoAsset[] = []
    for (const a of assets) {
      const d = await getJson<Detail>(api, `/api/assets/${a.id}`)
      if (a.has_thumb) await get(api, `/api/assets/${a.id}/thumb`)
      for (const kind of new Set([...(d.derivatives ?? []), ...(a.has_motion ? ['motion'] : [])])) {
        await get(api, `/api/assets/${a.id}/derivative/${kind}`)
      }
      // Sounds play from the grid without being opened; small pictures and fonts are drawn from their files.
      if (a.kind === 'audio' || ((a.kind === 'image' || a.kind === 'font' || a.kind === 'text') && a.size < 4_000_000)) {
        await get(api, `/api/assets/${a.id}/file`)
      }
      const like = (await (await api.get(`/api/assets?similar=${a.id}&limit=60&facets=false`)).json()) as { items?: { id: string }[] }
      similar[a.id] = (like.items ?? []).map((x) => x.id).filter((id) => id !== a.id)
      index.push({ ...a, palette: d.palette ?? a.palette })
    }
    console.log(`recorded ${assets.length} assets' records`)

    const demoIndex: DemoIndex = {
      assets: index,
      similar,
      supporting: assets.filter((a) => !shown.has(a.id)).map((a) => a.id),
      recorded: new Date().toISOString(),
      version,
    }
    writeFileSync(join(out, 'index.json'), JSON.stringify(demoIndex))
    writeFileSync(join(out, 'manifest.json'), JSON.stringify(manifest))
    await api.dispose()
    const size = readdirSync(files).reduce((n, f) => n + statSync(join(files, f)).size, 0)
    console.log(`${Object.keys(manifest).length} requests, ${readdirSync(files).length} files, ${Math.round(size / 1048576)} MB (wrote ${Math.round(stored / 1048576)} MB)`)
  } finally {
    await browser.close()
    await server.close()
  }
}

await main()
