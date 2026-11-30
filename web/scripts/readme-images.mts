// Makes the README's screenshots and the GitHub social preview card (docs/img/).
//
//   cargo build --release -p hoardd && (cd web && npm run build && node scripts/readme-images.mts)
//
// It fills a throwaway hoardd with the demo library of CC0 art (demo-library.mts), waits for thumbnails, then screenshots
// the portal in dark and light and lays the card out from the dark hero and explorer. The desktop shot is the portal
// as the desktop app shows it, drawn in a Windows 11 window. `node scripts/readme-images.mts social` lays out only the
// card again, from the shots the last run kept, without a server.
import { existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { chromium, type APIRequestContext, type Browser, type Page } from '@playwright/test'
import { cache, fetchArt, fillLibrary, find, openServer, repo, web } from './demo-library.mts'

const out = join(repo, 'docs', 'img')
/** The asset the hero opens. */
const HERO = 'Perseverance rover'

/** The demo assets each shot opens, by kind and a word of their name. */
type Picks = Record<'hero' | 'page' | 'material' | 'sheet' | 'sound' | 'desktop' | 'animation', string>

async function pick(api: APIRequestContext): Promise<Picks> {
  return {
    hero: await find(api, HERO, 'model'),
    page: await find(api, 'Flight helmet', 'model'),
    material: await find(api, 'Bricks113A', 'material'),
    sheet: await find(api, 'femaleAdventurer', 'sheet'),
    sound: await find(api, 'book flip 1', 'audio'),
    desktop: await find(api, 'Littlest Tokyo', 'model'),
    animation: await find(api, 'dancing cool', 'animation'),
  }
}

/** Re-encode a PNG as WebP in the browser (Chromium encodes WebP; Node doesn't without a dependency). */
async function webp(browser: Browser, png: Buffer, quality = 0.9): Promise<Buffer> {
  const page = await browser.newPage()
  const data = await page.evaluate(
    async ([src, q]) => {
      const img = new Image()
      img.src = src as string
      await img.decode()
      const c = document.createElement('canvas')
      c.width = img.naturalWidth
      c.height = img.naturalHeight
      c.getContext('2d')!.drawImage(img, 0, 0)
      return c.toDataURL('image/webp', q as number)
    },
    [`data:image/png;base64,${png.toString('base64')}`, quality],
  )
  await page.close()
  return Buffer.from(data.split(',')[1], 'base64')
}

/**
 * A screenshot: where it opens, what it does there before the picture is taken, whether it's the desktop app, and
 * preferences it's taken with (as prefs.ts keeps them).
 */
type Shot = {
  name: string
  path: (p: Picks) => string
  act?: (page: Page) => Promise<void>
  desktop?: boolean
  prefs?: Record<string, unknown>
}

const panel = (page: Page) => page.getByRole('complementary', { name: 'Asset details' })

// By name, so models and surfaces mix (newest would be the surfaces, whose materials are made last).
const SHOTS: Shot[] = [
  // The library's models biggest first (the scans and detailed models lead), the rover open beside them.
  { name: 'hero', path: (p) => `/?sort=size&kind=model#asset=${p.hero}` },
  // A model over the whole page: the 3D viewer big, its facts and downloads beside it.
  {
    name: 'page',
    path: (p) => `/?sort=name#asset=${p.page}`,
    act: async (page) => {
      await panel(page).getByRole('button', { name: 'Show full page' }).click()
    },
  },
  // A surface in the full-screen material viewer.
  {
    name: 'material',
    path: (p) => `/?sort=name&kind=material#asset=${p.material}`,
    act: async (page) => {
      await panel(page).getByRole('button', { name: 'Open the full-screen material viewer' }).click()
      await page.getByRole('dialog').getByRole('group', { name: 'Maps' }).waitFor({ timeout: 60_000 })
    },
  },
  // A sprite sheet over the whole page, its animation playing beside its sprites.
  {
    name: 'sheet',
    path: (p) => `/?sort=name&kind=sheet#asset=${p.sheet}`,
    act: async (page) => {
      await panel(page).getByRole('button', { name: 'Show full page' }).click()
    },
  },
  // The mesh explorer: every model in the library on its floor, the nearest ones loaded, animated characters moving.
  {
    name: 'explorer',
    path: () => `/?sort=name&kind=model`,
    act: async (page) => {
      await page.getByRole('button', { name: 'Explore these models in 3D' }).click()
      const dialog = page.getByRole('dialog')
      const hud = dialog.getByRole('status')
      await hud.waitFor({ timeout: 60_000 })
      // Loaded when nothing's been loading for a while.
      let quiet = 0
      for (let i = 0; i < 240 && quiet < 6; i++) {
        quiet = /loading/i.test(await hud.innerText()) ? 0 : quiet + 1
        await page.waitForTimeout(500)
      }
      // In among them: a step forward, looking a little less down.
      const fly = async (key: string, ms: number) => {
        await page.keyboard.down(key)
        await page.waitForTimeout(ms)
        await page.keyboard.up(key)
      }
      await fly('w', 350)
      const box = (await dialog.locator('canvas').boundingBox())!
      await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2)
      await page.mouse.down()
      await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2 - 18, { steps: 8 })
      await page.mouse.up()
      for (let i = 0, quiet = 0; i < 240 && quiet < 6; i++) {
        quiet = /loading/i.test(await hud.innerText()) ? 0 : quiet + 1
        await page.waitForTimeout(500)
      }
    },
  },
  // Animations: their thumbnails tracing each character's path, one playing on its character beside them.
  {
    name: 'animation',
    path: (p) => `/?sort=size&kind=animation#asset=${p.animation}`,
    prefs: { tilesAlwaysMove: true },
  },
  // Sounds: a grid of waveforms and one sound open.
  { name: 'sound', path: (p) => `/?sort=name&kind=audio#asset=${p.sound}` },
  // A search across kinds: models, materials and textures that are wood.
  { name: 'search', path: () => `/?q=wood` },
  // The desktop app's window: the library on this computer, Littlest Tokyo open.
  { name: 'desktop', path: (p) => `/?sort=size&kind=model#asset=${p.desktop}`, desktop: true },
]

async function shoot(browser: Browser, api: APIRequestContext, url: string, picks: Picks, shot: Shot, scheme: 'dark' | 'light'): Promise<Buffer> {
  const ctx = await browser.newContext({
    baseURL: url,
    storageState: await api.storageState(),
    viewport: { width: 1440, height: 860 },
    deviceScaleFactor: 2,
    colorScheme: scheme,
    reducedMotion: 'no-preference',
  })
  if (shot.prefs) {
    await ctx.addInitScript((p) => localStorage.setItem('hoard.prefs', JSON.stringify(p)), shot.prefs)
  }
  const page = await ctx.newPage()
  // The desktop app's portal is this one told it's the desktop app: no accounts, guests or server settings.
  if (shot.desktop) {
    await page.route('**/api/auth/status', async (route) => {
      const res = await route.fetch()
      await route.fulfill({ response: res, json: { ...(await res.json()), desktop: true } })
    })
  }
  await page.goto(shot.path(picks))
  if (shot.path(picks).includes('#asset=')) await panel(page).waitFor()
  await page.waitForLoadState('networkidle')
  await shot.act?.(page)
  // Thumbnails decoded, and the 3D previews given time to load their textures and draw.
  await page.waitForFunction(() => [...document.images].every((i) => i.complete))
  await tilesDrawn(page, shot.name)
  // Big models (tens of megabytes of textures) take a while to come in, longer in software GL.
  await page.waitForFunction(() => !document.body.innerText.includes('Loading model'), null, { timeout: 240_000 })
  await page.waitForTimeout(4000)
  // A page drawing many moving thumbnails and big models answers slowly in software GL.
  const png = await page.screenshot({ timeout: 120_000 })
  await ctx.close()
  return shot.desktop ? framed(browser, png, scheme) : png
}

/**
 * Waits for every tile in view to show its thumbnail, loaded and with something drawn in it, and fails naming the
 * tiles that don't within a minute: a thumbnail still being made, or one drawn empty (an FBX whose materials read as
 * invisible once made exactly that), shows as a blank square, which no screenshot should.
 */
async function tilesDrawn(page: Page, shot: string): Promise<void> {
  const blank = () =>
    page.evaluate(() => {
      const c = document.createElement('canvas')
      c.width = c.height = 16
      const g = c.getContext('2d', { willReadFrequently: true })!
      const inView = (r: DOMRect) => r.bottom > 0 && r.top < innerHeight && r.right > 0 && r.left < innerWidth
      return [...document.querySelectorAll<HTMLElement>('.tile')]
        .filter((t) => t.checkVisibility() && inView(t.getBoundingClientRect()))
        .filter((t) => {
          const img = t.querySelector<HTMLImageElement>('.art img')
          if (!img || !img.complete || !img.naturalWidth) return true
          g.clearRect(0, 0, 16, 16)
          g.drawImage(img, 0, 0, 16, 16)
          return !g.getImageData(0, 0, 16, 16).data.some((v, i) => i % 4 === 3 && v > 0)
        })
        .map((t) => t.querySelector('.hit')?.getAttribute('aria-label') ?? '?')
    })
  // Under the explorer or a viewer, the grid isn't what's pictured.
  if (await page.getByRole('dialog').count()) return
  let missing: string[] = []
  for (let i = 0; i < 60; i++) {
    missing = await blank()
    if (!missing.length) return
    await page.waitForTimeout(1000)
  }
  throw new Error(`${shot}: tiles without a thumbnail: ${missing.join('; ')}`)
}

/** Where the window sits in the desktop shot, around the 1440 × 860 portal and its 32 px title bar. */
const MARGIN = 56
const TITLE_BAR = 32

/** The portal in a Windows 11 window titled Hoard, its title bar following the color scheme, on a plain backdrop. */
async function framed(browser: Browser, shot: Buffer, scheme: 'dark' | 'light'): Promise<Buffer> {
  const icon = readFileSync(join(web, 'public/favicon.svg'), 'utf8')
  const dark = scheme === 'dark'
  const glyph = (d: string) => `<span><svg viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1">${d}</svg></span>`
  const page = await browser.newPage({ viewport: { width: 1440 + 2 * MARGIN, height: 860 + TITLE_BAR + 2 * MARGIN }, deviceScaleFactor: 2 })
  await page.setContent(`<!doctype html><html><head><style>
  * { box-sizing: border-box; margin: 0; }
  body { height: 100vh; overflow: hidden; display: grid; place-items: center;
         background: ${dark ? 'radial-gradient(120% 140% at 0% 0%, #2b3550 0%, #171c28 55%, #10141c 100%)' : 'radial-gradient(120% 140% at 0% 0%, #eef3fa 0%, #d9e2ef 55%, #c7d3e4 100%)'}; }
  .win { width: 1440px; border-radius: 8px; overflow: hidden; background: ${dark ? '#202020' : '#f3f3f3'};
         box-shadow: 0 0 0 1px ${dark ? '#ffffff26' : '#0000001f'}, 0 24px 64px ${dark ? '#000a' : '#1c27404d'}, 0 4px 14px ${dark ? '#0006' : '#1c274026'}; }
  .bar { height: ${TITLE_BAR}px; display: flex; align-items: center; color: ${dark ? '#ffffff' : '#000000'};
         font: 12px 'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif; }
  .bar > svg { width: 16px; height: 16px; margin: 0 8px 0 12px; }
  .caps { margin-left: auto; display: flex; height: 100%; }
  .caps span { width: 46px; display: grid; place-items: center; }
  .caps svg { width: 10px; height: 10px; }
  .shot { display: block; width: 1440px; height: 860px; }
</style></head><body><div class="win">
  <div class="bar">${icon}<span>Hoard</span><div class="caps">
    ${glyph('<path d="M0 5.5h10"/>')}${glyph('<rect x="0.5" y="0.5" width="9" height="9" rx="1.5"/>')}${glyph('<path d="M0.5 0.5l9 9M9.5 0.5l-9 9"/>')}
  </div></div>
  <img class="shot" src="data:image/png;base64,${shot.toString('base64')}">
</div></body></html>`)
  await page.waitForFunction(() => [...document.images].every((i) => i.complete))
  const png = await page.screenshot()
  await page.close()
  return png
}

/** The dark shots the social card is laid out from, by name: those just taken, or else those the last run kept. */
const CARD_SHOTS = ['hero', 'explorer'] as const

const png64 = (b: Buffer) => `data:image/png;base64,${b.toString('base64')}`

/**
 * GitHub's social preview, 1280 × 640: what Hoard is and does beside the library as it's used most, its grid with an
 * asset open, and the mesh explorer over its corner.
 */
function card(shots: Record<(typeof CARD_SHOTS)[number], Buffer>): string {
  const font = readFileSync(join(web, 'node_modules/@fontsource-variable/recursive/files/recursive-latin-wght-normal.woff2'))
  const icon = readFileSync(join(web, 'public/favicon.svg'), 'utf8')
  const chips = [
    'Self-hosted', 'Open source', '3D mesh explorer', 'Animations', 'Materials', 'Sprite sheets', 'Sounds',
    'Auto-tagging', 'Godot · Unity · Unreal', 'MCP for AI agents',
  ]
  // The hero is 1440 × 860; the window shows it from the grid's left edge (the filters cut), scaled by S.
  const S = 0.6
  const cut = 240
  return `<!doctype html><html><head><style>
  @font-face { font-family: Recursive; src: url(data:font/woff2;base64,${font.toString('base64')}) format('woff2'); font-weight: 300 1000; }
  * { box-sizing: border-box; margin: 0; }
  body { width: 1280px; height: 640px; overflow: hidden; font-family: Recursive, sans-serif; color: #e8eaf0; position: relative;
         background: radial-gradient(70% 90% at 100% 0%, #3a2c14 0%, #00000000 60%),
                     radial-gradient(120% 140% at 0% 0%, #273047 0%, #161b26 55%, #10141c 100%); }
  .text { position: absolute; left: 56px; top: 0; bottom: 0; width: 430px; display: flex; flex-direction: column; justify-content: center; gap: 24px; }
  .brand { display: flex; align-items: center; gap: 18px; }
  .brand svg { width: 70px; height: 70px; }
  h1 { font-size: 80px; font-weight: 750; letter-spacing: -0.02em; line-height: 1; }
  p { font-size: 28px; line-height: 1.25; font-weight: 420; color: #c3c8d4; }
  p b { color: #f2c46d; font-weight: 600; }
  ul { list-style: none; padding: 0; display: flex; flex-wrap: wrap; gap: 8px; }
  li { font-size: 17px; font-weight: 560; padding: 6px 12px; border-radius: 999px; background: #ffffff12; color: #d6dae3; border: 1px solid #ffffff1a; }
  .shot { position: absolute; border-radius: 14px; overflow: hidden; background: #0c0f15 no-repeat;
          box-shadow: 0 30px 80px #000a, 0 0 0 1px #ffffff24; }
  .hero { left: 520px; top: 40px; width: ${Math.round((1440 - cut) * S)}px; height: ${Math.round(860 * S)}px;
          background-image: url(${png64(shots.hero)}); background-size: ${1440 * S}px ${860 * S}px; background-position: -${cut * S}px 0; }
  /* The explorer's floor, without its title bar or key help. */
  .explorer { left: 488px; top: 392px; width: 380px; height: 220px; background-image: url(${png64(shots.explorer)});
              background-size: 170%; background-position: 50% 58%; }
</style></head><body>
  <div class="text">
    <div class="brand">${icon}<h1>Hoard</h1></div>
    <p>Every asset pack you own, <b>searchable</b>, <b>previewable</b> and one click from your game.</p>
    <ul>${chips.map((c) => `<li>${c}</li>`).join('')}</ul>
  </div>
  <div class="shot hero"></div>
  <div class="shot explorer"></div>
</body></html>`
}

async function socialCard(browser: Browser): Promise<void> {
  const shots = Object.fromEntries(CARD_SHOTS.map((n) => [n, readFileSync(join(cache, `last-${n}-dark.png`))])) as Parameters<typeof card>[0]
  const page = await browser.newPage({ viewport: { width: 1280, height: 640 } })
  await page.setContent(card(shots))
  await page.evaluate(() => document.fonts.ready)
  writeFileSync(join(out, 'social.png'), await page.screenshot())
  await page.close()
}

async function main(): Promise<void> {
  // Only some of them when named: `node scripts/readme-images.mts sheet sound`.
  const only = process.argv.slice(2)
  if (only.length === 1 && only[0] === 'social') {
    const browser = await chromium.launch()
    await socialCard(browser).finally(() => browser.close())
    console.log(`social.png: ${Math.round(statSync(join(out, 'social.png')).size / 1024)} KB`)
    return
  }
  if (!existsSync(join(web, 'dist/index.html'))) throw new Error('run `npm run build` in web first')
  await fetchArt()
  const server = await openServer()
  const url = server.url
  const browser = await chromium.launch({ args: ['--use-angle=default', '--ignore-gpu-blocklist'] })
  try {
    const api = await fillLibrary(server)
    const picks = await pick(api)
    // No "N new" in the top bar: what's new to this account isn't what Hoard looks like.
    await api.put('/api/me/news', { data: { seen: {}, off: true } })
    mkdirSync(out, { recursive: true })
    const made: string[] = []
    for (const shot of SHOTS.filter((s) => !only.length || only.includes(s.name))) {
      for (const scheme of ['dark', 'light'] as const) {
        const png = await shoot(browser, api, url, picks, shot, scheme)
        writeFileSync(join(cache, `last-${shot.name}-${scheme}.png`), png)
        writeFileSync(join(out, `${shot.name}-${scheme}.webp`), await webp(browser, png))
        made.push(`${shot.name}-${scheme}.webp`)
      }
    }
    if (!only.length || only.includes('social')) {
      await socialCard(browser)
      made.push('social.png')
    }
    await api.dispose()
    for (const f of made) console.log(`${f}: ${Math.round(statSync(join(out, f)).size / 1024)} KB`)
  } finally {
    await browser.close()
    await server.close()
  }
}

await main()
