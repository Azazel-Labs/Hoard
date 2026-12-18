import { addTags, type Asset, assetsOf, HOARD_HEADERS, uploadPack, waitReady } from '../support/api'
import { aseprite, png } from '../support/files'
import { spineAtlas, spineSkeleton } from '../support/skeletons'
import { expect, openPack, test, tile, unique } from '../support/test'

// Moving thumbnails are the whole library's setting, and turning them off deletes every one, so this runs after the
// rest (the "library-wide" project).

const COLORS: [number, number, number, number][] = [
  [230, 60, 60, 255],
  [60, 200, 90, 255],
  [70, 110, 240, 255],
  [240, 200, 40, 255],
  [200, 80, 220, 255],
]

/** How many frames an animated WebP has, or 0 when it isn't one. */
function webpFrames(b: Buffer): number {
  if (b.subarray(0, 4).toString('latin1') !== 'RIFF' || b.subarray(8, 12).toString('latin1') !== 'WEBP') return 0
  let frames = 0
  let animated = false
  for (let at = 12; at + 8 <= b.length; ) {
    const chunk = b.subarray(at, at + 4).toString('latin1')
    const size = b.readUInt32LE(at + 4)
    if (chunk === 'ANIM') animated = true
    if (chunk === 'ANMF') frames++
    at += 8 + size + (size & 1)
  }
  return animated ? frames : 0
}

test('2D animations get a moving thumbnail recorded by the browser that opens them, which plays on their tiles', async ({ page, api }) => {
  test.setTimeout(180_000)
  const set = (on: boolean | null) => api.put('/api/admin/settings', { headers: HOARD_HEADERS, data: { motion_thumbs: on } })
  const name = `E2E 2D motion ${unique()}`
  const walk = aseprite(8, [100, 150, 100, 100], (f) => COLORS[f], [['walk', 0, 3, 0]])
  const coins = png(48, 32, (x, y) => {
    const [c, r] = [Math.floor(x / 16), Math.floor(y / 16)]
    const inside = x % 16 >= 3 && x % 16 < 13 && y % 16 >= 3 && y % 16 < 13
    return inside && r * 3 + c < 5 ? COLORS[r * 3 + c] : [0, 0, 0, 0]
  })
  const pack = await uploadPack(api, name, [
    { relpath: 'hero.json', data: Buffer.from(JSON.stringify(spineSkeleton)) },
    { relpath: 'hero.atlas', data: Buffer.from(spineAtlas) },
    { relpath: 'hero.png', data: png(80, 40, (x) => (x < 40 ? [255, 0, 0, 255] : [0, 0, 255, 255])) },
    { relpath: 'walk.aseprite', data: walk },
    { relpath: 'coins.png', data: coins },
  ])
  try {
    await waitReady(api, [pack.id])
    let assets: Asset[] = []
    await expect
      .poll(async () => (assets = await assetsOf(api, pack.id)).find((a) => a.path === 'hero.json')?.kind, { timeout: 60_000 })
      .toBe('animation')
    const at = (path: string) => assets.find((a) => a.path === path)!
    await addTags(api, at('coins.png').id, ['spritesheet'])
    const put = (id: string) =>
      api.put(`/api/assets/${id}/motion?cols=2&ms=100,100`, {
        headers: { ...HOARD_HEADERS, 'Content-Type': 'image/png' },
        data: png(32, 16, (x) => (x < 16 ? COLORS[0] : COLORS[1])),
      })

    // Off (as it starts), a recording is turned away without being kept.
    expect(await (await put(at('walk.aseprite').id)).json()).toEqual({ made: false })
    expect((await api.get(`/api/assets/${at('walk.aseprite').id}/derivative/motion`)).status()).toBe(404)

    expect((await set(true)).ok()).toBe(true)
    // A picture that doesn't move doesn't take one.
    expect((await put(at('hero.png').id)).status()).toBe(400)

    // The tiles move only for someone who doesn't mind motion; the suite asks for less.
    await page.emulateMedia({ reducedMotion: 'no-preference' })
    await openPack(page, pack.id, name, '&sort=name')
    const panel = page.getByRole('complementary', { name: 'Asset details' })
    const motion = async (path: string) => {
      const a = (await (await api.get(`/api/assets/${at(path).id}`)).json()) as { has_motion?: boolean }
      return !!a.has_motion
    }

    // Opening a skeleton or an Aseprite file records its loop.
    await tile(page, 'Hero').filter({ hasText: '.json' }).click()
    await expect(page.locator('.skeleton2d canvas')).toBeVisible()
    await expect.poll(() => motion('hero.json'), { timeout: 30_000 }).toBe(true)
    await tile(page, at('walk.aseprite').name).click()
    await expect.poll(() => motion('walk.aseprite'), { timeout: 30_000 }).toBe(true)

    // A sprite sheet, once it's played as one.
    await tile(page, at('coins.png').name).click()
    expect(await motion('coins.png')).toBe(false)
    await panel.getByRole('checkbox', { name: 'Play as animation' }).check()
    await expect(panel.getByTestId('frame-count')).toHaveText(/ \/ 5$/)
    await expect.poll(() => motion('coins.png'), { timeout: 30_000 }).toBe(true)

    // Each is an animated WebP, frame for frame (the Aseprite file's four, the sheet's five filled cells).
    const frames = async (path: string) => {
      const res = await api.get(`/api/assets/${at(path).id}/derivative/motion`)
      expect(res.headers()['content-type']).toBe('image/webp')
      return webpFrames(await res.body())
    }
    expect(await frames('hero.json')).toBeGreaterThan(1)
    expect(await frames('walk.aseprite')).toBe(4)
    expect(await frames('coins.png')).toBe(5)

    // Pointed at, a tile plays it.
    await page.reload()
    const walkTile = tile(page, at('walk.aseprite').name)
    await walkTile.hover()
    await expect(page.locator(`img[src*="/api/assets/${at('walk.aseprite').id}/derivative/motion"]`)).toBeVisible()

    // Turned off, they're gone.
    expect((await set(false)).ok()).toBe(true)
    await expect.poll(() => motion('walk.aseprite')).toBe(false)
  } finally {
    await set(null)
    await api.post('/api/archive', { data: { packs: [pack.id] } })
    await api.post('/api/archive/purge', { data: { packs: [pack.id] } })
  }
})
