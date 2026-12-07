import { uploadPack, waitReady } from './support/api'
import { chords, sound, zipNames } from './support/files'
import { expect, openPack, test, tile, unique } from './support/test'

test('music in several files is one song, whose parts are played, named, taken out and put back', async ({ page, api }) => {
  const name = `E2E Songs ${unique()}`
  const pack = await uploadPack(api, name, [
    { relpath: 'Music/Cave_Loop.wav', data: chords(120, 16) },
    { relpath: 'Music/Cave_Intro.wav', data: chords(120, 8) },
    { relpath: 'Music/Cave_Outro.wav', data: chords(120, 6) },
    { relpath: 'Music/Harbor.wav', data: chords(90, 12) },
    { relpath: 'Sfx/thud.wav', data: sound('thud', 1) },
  ])
  try {
    await waitReady(api, [pack.id])
    await openPack(page, pack.id, name, '&sort=name')
    const panel = page.getByRole('complementary', { name: 'Asset details' })
    const parts = panel.getByTestId('song').getByRole('listitem')

    // A tile for the song, beside its three files and the rest.
    await expect(page.locator('.grid button.hit')).toHaveCount(6)
    await expect(tile(page, 'Cave loop')).toBeVisible()
    await expect(tile(page, 'Cave')).toContainText('3 parts')
    await tile(page, 'Cave').click()
    await expect(parts).toHaveText([/^Loop/, /^Intro/, /^Outro/])
    await parts.nth(1).getByRole('button', { name: 'Play Cave Intro' }).click()
    await expect(parts.nth(1).getByRole('button', { name: 'Pause Cave Intro' })).toBeVisible()

    // Its download is its parts.
    const zip = panel.getByRole('link', { name: 'Download all 3 parts' })
    const names = zipNames(await (await api.get((await zip.getAttribute('href'))!)).body())
    expect(names.filter((n) => n.endsWith('.wav'))).toHaveLength(3)
    expect(names.some((n) => n.endsWith('.dynamicmusic'))).toBe(false)

    // Saying what a part is.
    await panel.getByRole('button', { name: 'Edit parts' }).click()
    const outro = panel.getByRole('group', { name: 'Cave Outro' })
    await outro.getByLabel('Section').selectOption('Ending')
    await outro.getByLabel('Version').fill('slow')
    await panel.getByRole('button', { name: 'Save' }).click()
    await expect(parts.nth(2)).toContainText('Ending · Slow')

    // Out, and back as it was.
    await parts.nth(2).getByRole('button', { name: 'Take Cave Outro out of the song' }).click()
    await expect(parts).toHaveCount(2)
    await page.getByRole('button', { name: 'Undo' }).click()
    await expect(parts.nth(2)).toContainText('Ending · Slow')

    // A sound picked with the song goes into it.
    await page.getByRole('button', { name: 'Select', exact: true }).click()
    await tile(page, 'Harbor').click()
    await tile(page, 'Cave').click()
    await page.getByRole('region', { name: 'Selected assets' }).getByRole('button', { name: 'More' }).click()
    await page.getByRole('button', { name: 'Group as a song' }).click()
    await expect(parts).toHaveCount(4)

    // Taken apart, only its files are left.
    await panel.getByRole('button', { name: 'Ungroup' }).click()
    await expect(page.locator('.grid button.hit')).toHaveCount(5)
  } finally {
    await api.post('/api/archive', { data: { packs: [pack.id] } })
    await api.post('/api/archive/purge', { data: { packs: [pack.id] } })
  }
})

test('a song plays section by section with no gap, and changes version where it is', async ({ page, api }) => {
  const name = `E2E Song player ${unique()}`
  const pack = await uploadPack(api, name, [
    { relpath: 'Music/Cave_Intro.wav', data: chords(120, 2) },
    { relpath: 'Music/Cave_Loop.wav', data: chords(120, 32) },
    { relpath: 'Music/Cave_Loop_Instrumental.wav', data: chords(120, 32, 24_000) },
    { relpath: 'Music/Cave_Outro.wav', data: chords(120, 2.5) },
  ])
  // When each section starts on the audio clock, from where in it, and how long it is.
  await page.addInitScript(() => {
    const log: { when: number; at: number; secs: number }[] = []
    Object.assign(window, { started: log })
    const start = AudioBufferSourceNode.prototype.start
    AudioBufferSourceNode.prototype.start = function (when = 0, at = 0) {
      log.push({ when, at, secs: this.buffer!.duration })
      start.call(this, when, at)
    }
  })
  const started = () => page.evaluate(() => (window as unknown as { started: { when: number; at: number; secs: number }[] }).started)
  try {
    await waitReady(api, [pack.id])
    await openPack(page, pack.id, name, '&sort=name')
    await tile(page, 'Cave').click()
    const song = page.getByTestId('song-player')
    const sections = song.getByRole('group', { name: 'Section' }).getByRole('button')
    await expect(sections).toHaveText([/Intro/, /Loop/, /Outro/])
    await expect(sections.nth(0)).toHaveAttribute('aria-current', 'true')

    // Into the loop, and round it.
    await song.getByRole('button', { name: 'Play' }).click()
    await expect(sections.nth(1)).toHaveAttribute('aria-current', 'true')
    await expect.poll(async () => (await started()).length).toBeGreaterThanOrEqual(3)
    const [intro, loop, again] = await started()
    expect(loop.when).toBeCloseTo(intro.when + 2, 4)
    expect(again.when).toBeCloseTo(loop.when + 32, 4)
    expect(again.at).toBe(0)

    // Another version goes on from the same moment.
    const n = (await started()).length
    await song.getByRole('button', { name: 'Instrumental' }).click()
    await expect(song.getByRole('button', { name: 'Instrumental' })).toHaveAttribute('aria-pressed', 'true')
    await expect.poll(async () => (await started()).length).toBeGreaterThan(n)
    const swap = (await started())[n]
    const into = (swap.when - loop.when) % 32
    expect(Math.abs(swap.at - into)).toBeLessThan(0.001)

    // The way out: the ending, then stopped and back at the start.
    await song.getByRole('button', { name: 'Next: Outro' }).click()
    // The graph has all three, each over its button; near the end of the loop's, it's nearly over.
    const pieces = song.getByRole('slider').locator('.piece')
    await expect(pieces).toHaveCount(3)
    const piece = (await pieces.nth(1).boundingBox())!
    const button = (await sections.nth(1).boundingBox())!
    expect(Math.abs(piece.x - button.x)).toBeLessThan(1)
    expect(Math.abs(piece.width - button.width)).toBeLessThan(1)
    await page.mouse.click(piece.x + piece.width - 2, piece.y + piece.height / 2)
    await expect(sections.nth(2)).toHaveAttribute('aria-current', 'true')
    await expect(song.getByRole('button', { name: 'Play' })).toBeVisible()
    await expect(sections.nth(0)).toHaveAttribute('aria-current', 'true')
    const log = await started()
    const outro = log.at(-1)!
    const last = log.findLast((s) => s.at > 31)!
    expect(outro.secs).toBeCloseTo(2.5, 3)
    expect(outro.when).toBeGreaterThanOrEqual(last.when + 32 - last.at - 0.0001)
  } finally {
    await api.post('/api/archive', { data: { packs: [pack.id] } })
    await api.post('/api/archive/purge', { data: { packs: [pack.id] } })
  }
})

test('the whole song, its loop with what ends it, and the loop in pieces each play by themselves', async ({ page, api }) => {
  const name = `E2E Song order ${unique()}`
  const pack = await uploadPack(api, name, [
    { relpath: 'Music/Sea_FULL_Loop.wav', data: chords(120, 32) },
    { relpath: 'Music/Sea_FULL_End.wav', data: chords(120, 34) },
    { relpath: 'Music/Sea_End_Stinger.wav', data: chords(120, 2) },
    { relpath: 'Music/Sea_Part_A_Loop.wav', data: chords(120, 14) },
    { relpath: 'Music/Sea_Part_B_Loop.wav', data: chords(120, 18) },
  ])
  try {
    await waitReady(api, [pack.id])
    await openPack(page, pack.id, name, '&sort=name')
    await tile(page, 'Sea').click()
    const song = page.getByTestId('song-player')
    const sections = song.getByRole('group', { name: 'Section' }).getByRole('button')
    await expect(sections).toHaveText([/Whole song/, /Loop/, /Outro/, /Part 1/, /Part 2/])
    const pieces = song.getByRole('slider').locator('.piece')
    await expect(pieces).toHaveCount(1)

    // The loop, then what ends it, though its pieces are there too.
    await sections.nth(1).click()
    await expect(sections.nth(1)).toHaveAttribute('aria-current', 'true')
    await expect(pieces).toHaveCount(2)
    await song.getByRole('button', { name: 'Next: Outro' }).click()
    const loop = (await pieces.nth(0).boundingBox())!
    await page.mouse.click(loop.x + loop.width - 2, loop.y + loop.height / 2)
    await expect(sections.nth(2)).toHaveAttribute('aria-current', 'true')
  } finally {
    await api.post('/api/archive', { data: { packs: [pack.id] } })
    await api.post('/api/archive/purge', { data: { packs: [pack.id] } })
  }
})
