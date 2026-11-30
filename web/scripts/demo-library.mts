// The demo library: CC0 art (models from Poly Haven, as glTF and USD, surfaces from ambientCG, sounds, sprite sheets
// and fonts from Kenney and animated characters from Quaternius, both by way of OpenGameArt), and detailed models to
// show off with (NASA's and the Smithsonian's scans, Khronos' samples, Littlest Tokyo under CC BY, and Microsoft
// Rocketbox's people and their motion capture under MIT, each pack with its credit beside it) fetched into
// target/readme-assets (once; later runs reuse it), and a hoardd filled with it. Both the README's screenshots
// (readme-images.mts) and the online demo (demo-site.mts) are made from it.
//
// The server is a throwaway hoardd on its own data folder, unless HOARD_URL names one that's already running (the
// release's container image, in CI), which is filled the same way.
import { execFileSync, spawn, type ChildProcess } from 'node:child_process'
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:net'
import { tmpdir } from 'node:os'
import { dirname, join, relative, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { request, type APIRequestContext } from '@playwright/test'

export const web = resolve(dirname(fileURLToPath(import.meta.url)), '..')
export const repo = resolve(web, '..')
export const cache = join(repo, 'target', 'readme-assets')
export const USER = 'demo'
export const PASSWORD = 'demo-password-123'
export const HEADERS = { 'X-Hoard': '1' }

/** Poly Haven models by pack; each comes as its 1k glTF with its textures. */
const MODELS: Record<string, string[]> = {
  'Poly Haven Props': [
    'treasure_chest', 'Lantern_01', 'Barrel_01', 'Camera_01', 'Television_01', 'wine_bottles_01',
    'rubber_duck_toy', 'Ukulele_01', 'chess_set', 'tea_set_01', 'food_apple_01',
  ],
  'Poly Haven Furniture': ['sofa_02', 'wooden_table_02', 'modern_arm_chair_01', 'GothicCabinet_01', 'Chandelier_03'],
  'Poly Haven Statues and Plants': [
    'marble_bust_01', 'horse_statue_01', 'concrete_cat_statue', 'potted_plant_04', 'rock_moss_set_02',
  ],
  // Scans and dense models, the cliff in the millions of triangles.
  'Poly Haven Scans': ['ship_pinnace', 'dutch_ship_large_01', 'lion_head', 'coastal_cliff_04'],
}
/** Poly Haven models that come as their 1k USDC instead. */
const USD_MODELS = ['Drill_01', 'boombox', 'brass_vase_01', 'Rockingchair_01', 'vintage_video_camera', 'ornate_mirror_01']
/** ambientCG surfaces, as their 1K JPG zips. */
const SURFACES = [
  'Bricks113A', 'Planks040', 'PavingStones152', 'Fabric086', 'Bark016', 'Wood096', 'Ground111', 'Concrete049',
  'Asphalt033', 'Tiles141', 'Grass005', 'Metal063', 'Rock064', 'Gravel043', 'Clay005',
]
/** CC0 packs as OpenGameArt keeps them: the pack's name, its zip, and which of its files to add. */
const OPENGAMEART: { pack: string; zip: string; keep: RegExp }[] = [
  { pack: 'Kenney Toon Characters', zip: 'kenney_toonCharacters1.zip', keep: /\/(Tilesheet\/[^/]+HD\.(png|xml)|Preview\.png|License\.txt)$/ },
  { pack: 'Kenney Interface Sounds', zip: 'kenney_interfaceSounds.zip', keep: /(\.ogg|License\.txt)$/ },
  { pack: 'Kenney RPG Audio', zip: 'RPGsounds_Kenney.zip', keep: /(\.ogg|license\.txt)$/ },
  { pack: 'Kenney Fonts', zip: 'ken_fonts.zip', keep: /\.(ttf|txt)$/ },
  // Characters as FBX, each with its clips, which Hoard makes animations of their own; the previews become covers.
  {
    pack: 'Quaternius Mechs',
    zip: 'animated_mech_pack_-_march_2021.zip',
    keep: /\/(FBX\/[^/]+\.fbx|Textures\/[^/]+\.png|Preview2?\.(jpg|png)|License\.txt)$/,
  },
  { pack: 'Quaternius Farm Animals', zip: 'Farm Animals by @Quaternius.zip', keep: /\/(FBX\/[^/]+\.fbx|License\.txt)$/ },
]

const KHRONOS = 'https://raw.githubusercontent.com/KhronosGroup/glTF-Sample-Assets/e124e8d8d7330a5372bc2b4d00d39a4a9d7997ea/Models'
const THREE = 'https://raw.githubusercontent.com/mrdoob/three.js/8447d7a023233bc00491e4e656f8d68859fee274/examples/models/gltf'
const ROCKETBOX = 'https://raw.githubusercontent.com/microsoft/Microsoft-Rocketbox/0943055db6ec570bcef9f2c8b41c9e5467c808f9'
const SMITHSONIAN = 'https://3d-api.si.edu/content/document/3d_package:'
const helmet = ['BaseColor', 'Normal', 'OcclusionRoughMetal'].flatMap((map) =>
  ['GlassPlastic', 'LeatherParts', 'Lenses', 'MetalParts', 'RubberWood'].map((m) => `FlightHelmet_Materials_${m}Mat_${map}.png`),
)
const rocketbox = (avatar: string, code: string, clips: string[]) => ({
  [`${avatar}/${avatar}.fbx`]: `${ROCKETBOX}/Assets/Avatars/Professions/${avatar}/Export/${avatar}.fbx`,
  ...Object.fromEntries(
    ['body_color', 'body_normal', 'body_specular', 'head_color', 'head_normal', 'head_specular', 'opacity_color'].map((t) => [
      `${avatar}/Textures/${code}_${t}.tga`,
      `${ROCKETBOX}/Assets/Avatars/Professions/${avatar}/Textures/${code}_${t}.tga`,
    ]),
  ),
  ...Object.fromEntries(
    clips.map((c) => [`${avatar}/Animations/${c}.fbx`, `${ROCKETBOX}/Assets/Animations/all_animations_max_motextr_static/${c}.max.fbx`]),
  ),
})
/** Detailed models fetched as their makers keep them: each pack's files by where they go in it, a URL or the text of
 *  the credit or license to file beside them. */
const SHOWCASE: { pack: string; files: Record<string, string> }[] = [
  {
    pack: 'NASA and Smithsonian',
    files: {
      'Perseverance Rover.glb':
        'https://assets.science.nasa.gov/content/dam/science/cds/3d/resources/model/mars-2020-perseverance-rover/Mars%202020%20Perseverance%20Rover.glb',
      'Apollo 11 Command Module Columbia.glb': `${SMITHSONIAN}d8c6457e-4ebc-11ea-b77f-2e728ce88125/resources/apollo_exterior-150k-4096.glb`,
      'Credits.txt':
        'Perseverance Rover: NASA/JPL-Caltech (https://science.nasa.gov/resource/mars-perseverance-rover-3d-model/), not under copyright.\n' +
        'Apollo 11 Command Module Columbia: Smithsonian National Air and Space Museum (https://3d.si.edu), CC0.\n',
    },
  },
  {
    pack: 'Khronos glTF Samples',
    files: {
      'FlightHelmet/FlightHelmet.gltf': `${KHRONOS}/FlightHelmet/glTF/FlightHelmet.gltf`,
      'FlightHelmet/FlightHelmet.bin': `${KHRONOS}/FlightHelmet/glTF/FlightHelmet.bin`,
      ...Object.fromEntries(helmet.map((f) => [`FlightHelmet/${f}`, `${KHRONOS}/FlightHelmet/glTF/${f}`])),
      'Credits.txt': 'Flight Helmet from the Khronos glTF Sample Assets (https://github.com/KhronosGroup/glTF-Sample-Assets), CC0.\n',
    },
  },
  {
    pack: 'Littlest Tokyo',
    files: {
      'LittlestTokyo.glb': `${THREE}/LittlestTokyo.glb`,
      'Credits.txt':
        'Littlest Tokyo by Glen Fox (https://www.artstation.com/artwork/1AGwX), CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/).\n',
    },
  },
  {
    pack: 'Microsoft Rocketbox',
    files: {
      ...rocketbox('Business_Female_01', 'f014', ['f_dancing_cool', 'f_cheer_01', 'f_claphands_01']),
      ...rocketbox('Business_Male_01', 'm005', ['m_dancing_silly', 'm_wave_01', 'm_cheer_01']),
      'LICENSE.md': `${ROCKETBOX}/LICENSE.md`,
    },
  },
]

async function download(url: string, to: string): Promise<void> {
  if (existsSync(to)) return
  const res = await fetch(url)
  if (!res.ok) throw new Error(`${url}: ${res.status}`)
  mkdirSync(dirname(to), { recursive: true })
  writeFileSync(to, Buffer.from(await res.arrayBuffer()))
}

type PolyFile = { url: string; include?: Record<string, { url: string }> }

/** A Poly Haven model at 1k, in `format` (`gltf` or `usd`), with the textures it uses. */
async function fetchModel(id: string, format: 'gltf' | 'usd', ext: string): Promise<void> {
  const dir = join(cache, `polyhaven-${format}`, id)
  if (existsSync(join(dir, `${id}_1k.${ext}`))) return
  const files = (await (await fetch(`https://api.polyhaven.com/files/${id}`)).json()) as Record<string, Record<string, Record<string, PolyFile>>>
  const f = files[format]['1k'][format]
  for (const [path, inc] of Object.entries(f.include ?? {})) await download(inc.url, join(dir, path))
  await download(f.url, join(dir, `${id}_1k.${ext}`))
  console.log(`fetched ${id}.${ext}`)
}

/** Unpack a zip: Windows' own bsdtar reads zips (Git's GNU tar doesn't); elsewhere, unzip. */
function unzip(zip: string, dir: string): void {
  mkdirSync(dir, { recursive: true })
  if (process.platform === 'win32') {
    execFileSync(join(process.env.SystemRoot ?? 'C:\\Windows', 'System32', 'tar.exe'), ['-xf', zip, '-C', dir])
  } else {
    execFileSync('unzip', ['-oq', zip, '-d', dir])
  }
}

export async function fetchArt(): Promise<void> {
  for (const id of Object.values(MODELS).flat()) await fetchModel(id, 'gltf', 'gltf')
  for (const id of USD_MODELS) await fetchModel(id, 'usd', 'usdc')
  for (const id of SURFACES) {
    const zip = join(cache, 'ambientcg', `${id}_1K-JPG.zip`)
    await download(`https://ambientcg.com/get?file=${id}_1K-JPG.zip`, zip)
    const dir = join(cache, 'ambientcg', `${id}_1K-JPG`)
    if (!existsSync(dir) || !readdirSync(dir).length) unzip(zip, dir)
  }
  for (const { pack, files } of SHOWCASE) {
    for (const [path, from] of Object.entries(files)) {
      const to = join(cache, 'showcase', pack, path)
      if (from.startsWith('https://')) await download(from, to)
      else if (!existsSync(to)) {
        mkdirSync(dirname(to), { recursive: true })
        writeFileSync(to, from)
      }
    }
    console.log(`fetched ${pack}`)
  }
  for (const k of OPENGAMEART) {
    const zip = join(cache, 'opengameart', k.zip)
    await download(`https://opengameart.org/sites/default/files/${encodeURIComponent(k.zip)}`, zip)
    const dir = zip.replace(/\.zip$/, '')
    if (!existsSync(dir) || !readdirSync(dir).length) unzip(zip, dir)
  }
}

/** An ambientCG set's texture maps, without the Blender, USD, MaterialX and Godot files that come with them. */
const surfaceMaps = (dir: string) => files(dir).filter((f) => /_(Color|NormalGL|Roughness|AmbientOcclusion|Displacement|Metalness|Opacity)\.jpg$/.test(f))

function files(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? files(join(dir, e.name)) : [join(dir, e.name)],
  )
}

async function upload(api: APIRequestContext, name: string, paths: string[], root: string): Promise<string> {
  const form = new FormData()
  form.append('name', name)
  for (const p of paths) {
    const rel = relative(root, p).replaceAll('\\', '/')
    form.append('relpath', rel)
    form.append('file', new Blob([new Uint8Array(readFileSync(p))]), rel.split('/').pop())
  }
  const res = await api.post('/api/packs', { multipart: form, timeout: 600_000 })
  if (!res.ok()) throw new Error(`upload of ${name}: ${res.status()} ${await res.text()}`)
  return ((await res.json()) as { id: string }).id
}

/** Wait until every pack in `ids` is ready and no job is queued or running. */
export async function settle(api: APIRequestContext, ids: string[]): Promise<void> {
  const deadline = Date.now() + 30 * 60_000
  for (;;) {
    const packs = (await (await api.get('/api/packs')).json()) as { id: string; name: string; status: string; error?: string }[]
    const mine = packs.filter((p) => ids.includes(p.id))
    const failed = mine.find((p) => p.status === 'failed')
    if (failed) throw new Error(`${failed.name} failed: ${failed.error}`)
    const jobs = (await (await api.get('/api/admin/jobs')).json()) as { status: string }[]
    if (mine.every((p) => p.status === 'ready') && !jobs.some((j) => j.status === 'queued' || j.status === 'running')) return
    if (Date.now() > deadline) throw new Error('the library took too long to settle')
    await new Promise((r) => setTimeout(r, 1000))
  }
}

function freePort(): Promise<number> {
  return new Promise((ok, fail) => {
    const srv = createServer()
    srv.on('error', fail)
    srv.listen(0, '127.0.0.1', () => {
      const a = srv.address()
      srv.close(() => ok(typeof a === 'object' && a ? a.port : 0))
    })
  })
}

function hoardd(): string {
  if (process.env.HOARD_BIN) return resolve(process.env.HOARD_BIN)
  const exe = process.platform === 'win32' ? 'hoardd.exe' : 'hoardd'
  const found = ['target/release', 'target/debug', 'target/agent/release', 'target/agent/debug']
    .map((d) => join(repo, d, exe))
    .filter(existsSync)
    .sort((a, b) => statSync(b).mtimeMs - statSync(a).mtimeMs)
  if (!found.length) throw new Error('build hoardd first, or set HOARD_BIN or HOARD_URL')
  return found[0]
}

async function waitUp(url: string, child?: ChildProcess): Promise<void> {
  for (let i = 0; i < 1200; i++) {
    if (child && child.exitCode !== null) throw new Error(`hoardd exited (${child.exitCode})`)
    try {
      if ((await fetch(`${url}/api/auth/status`)).ok) return
    } catch {
      // not up yet
    }
    await new Promise((r) => setTimeout(r, 100))
  }
  throw new Error(`hoardd at ${url} did not answer`)
}

/** A server to fill: where it is, the folder its library goes in, and how to be done with it. */
export interface Server {
  url: string
  /** Where to add a managed location when it has none: the container's /library (HOARD_LIBRARY), or ours. */
  library: string
  close(): Promise<void>
}

/** HOARD_URL's server, or a throwaway hoardd serving `webDir`. */
export async function openServer(webDir = join(web, 'dist')): Promise<Server> {
  if (process.env.HOARD_URL) {
    const url = process.env.HOARD_URL.replace(/\/$/, '')
    await waitUp(url)
    return { url, library: process.env.HOARD_LIBRARY ?? '/library', close: async () => {} }
  }
  const root = mkdtempSync(join(tmpdir(), 'hoard-demo-'))
  const port = await freePort()
  const url = `http://127.0.0.1:${port}`
  mkdirSync(join(root, 'data'))
  mkdirSync(join(root, 'library'))
  const child = spawn(hoardd(), ['--listen', `127.0.0.1:${port}`, '--data-dir', join(root, 'data'), '--web-dir', webDir], {
    stdio: 'ignore',
  })
  await waitUp(url, child)
  return {
    url,
    library: join(root, 'library'),
    close: async () => {
      child.kill()
      await new Promise((r) => setTimeout(r, 500))
      rmSync(root, { recursive: true, force: true })
    },
  }
}

/** Sign in (setting up the first account if need be), add the art as packs, and wait for it all to be analyzed. */
export async function fillLibrary(server: Server): Promise<APIRequestContext> {
  const anon = await request.newContext({ baseURL: server.url, extraHTTPHeaders: HEADERS })
  const status = (await (await anon.get('/api/auth/status')).json()) as { setup_needed?: boolean }
  if (status.setup_needed) await anon.post('/api/auth/setup', { data: { username: USER, password: PASSWORD } })
  await anon.dispose()
  const api = await request.newContext({ baseURL: server.url, extraHTTPHeaders: HEADERS })
  const login = await api.post('/api/auth/login', { data: { username: USER, password: PASSWORD } })
  if (!login.ok()) throw new Error(`sign-in: ${login.status()} ${await login.text()}`)
  const { locations } = (await (await api.get('/api/admin/locations')).json()) as { locations: unknown[] }
  if (!locations.length) {
    const res = await api.post('/api/admin/locations', {
      data: { name: 'Library', mode: 'managed', path: server.library, catch_all: true },
    })
    if (!res.ok()) throw new Error(`adding a location: ${res.status()} ${await res.text()}`)
  }
  await api.put('/api/admin/settings', { data: { store_lookup: false, update_check: false } })
  // Already filled (a second run against the same HOARD_URL): use what's there.
  const have = (await (await api.get('/api/packs')).json()) as { id: string; name: string }[]
  const named = new Map(have.map((p) => [p.name, p.id]))
  const ids: string[] = []
  const add = async (name: string, paths: () => string[], root: string) => {
    ids.push(named.get(name) ?? (await upload(api, name, paths(), root)))
  }
  for (const [name, models] of Object.entries(MODELS)) {
    const dir = join(cache, 'polyhaven-gltf')
    await add(name, () => models.flatMap((m) => files(join(dir, m))), dir)
  }
  const usd = join(cache, 'polyhaven-usd')
  await add('Poly Haven USD', () => USD_MODELS.flatMap((m) => files(join(usd, m))), usd)
  const surfaces = join(cache, 'ambientcg')
  await add('ambientCG Surfaces', () => SURFACES.flatMap((s) => surfaceMaps(join(surfaces, `${s}_1K-JPG`))), surfaces)
  for (const k of OPENGAMEART) {
    const dir = join(cache, 'opengameart', k.zip.replace(/\.zip$/, ''))
    await add(k.pack, () => files(dir).filter((f) => k.keep.test(f.replaceAll('\\', '/'))), dir)
  }
  for (const { pack } of SHOWCASE) {
    const dir = join(cache, 'showcase', pack)
    await add(pack, () => files(dir), dir)
  }
  await settle(api, ids)
  return api
}

/** The first asset of `kind` that a search for `q` finds. */
export async function find(api: APIRequestContext, q: string, kind: string): Promise<string> {
  const found = (await (await api.get('/api/assets', { params: { q, kind, limit: 5 } })).json()) as { items: { id: string }[] }
  if (!found.items.length) throw new Error(`no ${kind} called ${q}`)
  return found.items[0].id
}
