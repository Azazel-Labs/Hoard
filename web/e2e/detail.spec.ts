import type { Locator } from '@playwright/test'
import { crate } from './support/files'
import { MODELS } from './support/seed'
import { addTags, assetsOf, uploadPack, waitReady } from './support/api'
import { expect, openPack, test, tile, unique } from './support/test'

test.describe('Asset details', () => {
  test('the name is edited where it is: same place and size, Enter saves, Escape gives up', async ({ page, api }) => {
    const name = `E2E Rename ${unique()}`
    const { obj, mtl, texture } = crate()
    const pack = await uploadPack(api, name, [
      { relpath: 'crate.obj', data: obj },
      { relpath: 'crate.mtl', data: mtl },
      { relpath: 'crate_diffuse.png', data: texture },
    ])
    await waitReady(api, [pack.id])
    await openPack(page, pack.id, name, '&sort=name')
    await tile(page, 'Crate').first().click()

    const panel = page.getByRole('complementary', { name: 'Asset details' })
    const heading = panel.getByRole('heading', { level: 2 })
    await expect(heading).toHaveText('Crate')
    const before = await heading.boundingBox()

    await heading.click()
    await expect(heading).toHaveAttribute('contenteditable', 'plaintext-only')
    await expect(heading).toBeFocused()
    expect(await heading.boundingBox()).toEqual(before)

    // Escape gives up without closing the panel.
    await page.keyboard.press('End')
    await page.keyboard.type(' nope')
    await page.keyboard.press('Escape')
    await expect(heading).toHaveText('Crate')
    await expect(heading).not.toHaveAttribute('contenteditable')
    await expect(panel).toBeVisible()

    await heading.click()
    await page.keyboard.press('End')
    await page.keyboard.type(' (wood)')
    await page.keyboard.press('Enter')
    await expect(heading).toHaveText('Crate (wood)')
    await expect(heading).not.toHaveAttribute('contenteditable')
    await expect
      .poll(async () => (await assetsOf(api, pack.id)).some((a) => a.name === 'Crate (wood)'))
      .toBe(true)

    // A very long tag fades out instead of pushing the panel sideways.
    // (Tags are up to 64 characters.)
    const long = 'note:an-extremely-long-tag-someone-pasted-in-by-mistake-oops'
    const id = (await assetsOf(api, pack.id)).find((a) => a.name === 'Crate (wood)')!.id
    await addTags(api, id, [long])
    await page.reload()
    const chip = panel.locator('.chip.long-ns, .chip.long').first()
    await expect(chip).toHaveAttribute('title', new RegExp(`^${long}`))
    expect((await chip.boundingBox())!.width).toBeLessThan(340)
    expect(await panel.evaluate((el) => el.scrollWidth - el.clientWidth)).toBeLessThanOrEqual(0)
  })

  test('a description written in the panel is kept, and Cancel leaves it as it was', async ({ page, api }) => {
    const name = `E2E Describe ${unique()}`
    const { obj, mtl, texture } = crate()
    const pack = await uploadPack(api, name, [
      { relpath: 'crate.obj', data: obj },
      { relpath: 'crate.mtl', data: mtl },
      { relpath: 'crate_diffuse.png', data: texture },
    ])
    await waitReady(api, [pack.id])
    await openPack(page, pack.id, name, '&sort=name')
    await tile(page, 'Crate').first().click()
    const panel = page.getByRole('complementary', { name: 'Asset details' })

    await panel.getByRole('button', { name: 'Write a description' }).click()
    await panel.getByRole('textbox', { name: 'Your description' }).fill('A sturdy wooden crate.')
    await panel.getByRole('button', { name: 'Save' }).click()
    await expect(panel.getByText('A sturdy wooden crate.')).toBeVisible()
    await expect(panel.getByRole('textbox', { name: 'Your description' })).toHaveCount(0)

    await panel.getByRole('button', { name: 'Edit description' }).click()
    await panel.getByRole('textbox', { name: 'Your description' }).fill('Something else')
    await panel.getByRole('button', { name: 'Cancel' }).click()
    await expect(panel.getByText('A sturdy wooden crate.')).toBeVisible()

    const saved = (await assetsOf(api, pack.id)).find((a) => a.name === 'Crate' && a.kind === 'model')!
    const read = (await (await api.get(`/api/assets/${saved.id}`)).json()) as { description: string | null }
    expect(read.description).toBe('A sturdy wooden crate.')
  })

  test('a link in the panel opens the asset at the top; Back returns to the one before, scrolled where it was', async ({ page, seed }) => {
    await page.setViewportSize({ width: 1400, height: 640 })
    await openPack(page, seed.packs[MODELS], MODELS, '&sort=name')
    await tile(page, 'Crate').first().click()
    const panel = page.getByRole('complementary', { name: 'Asset details' })
    const heading = panel.getByRole('heading', { level: 2 })
    await expect(heading).toHaveText('Crate')
    const crateUrl = page.url()
    // The crate needs its .mtl, a supporting file (also named Crate).
    const link = panel.getByRole('button', { name: /material file/ })
    await link.scrollIntoViewIfNeeded()
    const down = await panel.evaluate((el) => el.scrollTop)
    expect(down).toBeGreaterThan(50)

    await link.click()
    await expect(page).not.toHaveURL(crateUrl)
    await expect(panel.getByText('crate.mtl').first()).toBeVisible()
    await expect.poll(() => panel.evaluate((el) => el.scrollTop)).toBe(0)

    await page.goBack()
    await expect(page).toHaveURL(crateUrl)
    await expect.poll(() => panel.evaluate((el) => el.scrollTop)).toBeGreaterThan(down - 2)
    await page.goForward()
    await expect(page).not.toHaveURL(crateUrl)
    await expect.poll(() => panel.evaluate((el) => el.scrollTop)).toBe(0)
    await page.goBack()
    await expect(page).toHaveURL(crateUrl)
    await expect(heading).toHaveText('Crate')
    // And Back once more closes the panel, as opening it was the step before.
    await page.goBack()
    await expect(panel).toHaveCount(0)
  })

  test('Share copies a link that opens the asset', async ({ page, context, seed }) => {
    await context.grantPermissions(['clipboard-read', 'clipboard-write'])
    await openPack(page, seed.packs[MODELS], MODELS, '&sort=name')
    await tile(page, 'Crate').first().click()
    const panel = page.getByRole('complementary', { name: 'Asset details' })
    await expect(panel.getByRole('heading', { level: 2 })).toHaveText('Crate')

    await panel.getByRole('button', { name: 'Share' }).click()
    await expect(panel.getByRole('status').filter({ hasText: /^Copied link$/ })).toBeAttached()
    const link = await page.evaluate(() => navigator.clipboard.readText())
    expect(link).toMatch(/^http:\/\/[^#?]+\/#asset=[\w-]+$/)

    // Opened somewhere else, with nothing else in the address, it shows the same asset.
    const other = await context.newPage()
    await other.goto(link)
    const opened = other.getByRole('complementary', { name: 'Asset details' })
    await expect(opened.getByRole('heading', { level: 2 })).toHaveText('Crate')
    await other.close()
  })

  test('the download section ends the list, folds under its heading, and stays folded after a reload', async ({ page, seed }) => {
    await page.setViewportSize({ width: 1400, height: 700 })
    await openPack(page, seed.packs[MODELS], MODELS, '&sort=name')
    await tile(page, 'Crate').first().click()
    const panel = page.getByRole('complementary', { name: 'Asset details' })
    await expect(panel.getByRole('heading', { level: 2 })).toHaveText('Crate')
    const download = panel.getByRole('link', { name: /^Download/ }).first()
    const heading = panel.locator('footer summary')

    // Scrolled to the top, the download is below the fold, not pinned over the details.
    await panel.evaluate((el) => (el.scrollTop = 0))
    await expect(download).not.toBeInViewport()
    await heading.scrollIntoViewIfNeeded()
    await expect(download).toBeInViewport()

    await heading.click()
    await expect(download).toBeHidden()
    await page.reload()
    await expect(panel.getByRole('heading', { level: 2 })).toHaveText('Crate')
    await expect(panel.locator('footer summary')).toBeAttached()
    await expect(download).toBeHidden()

    await panel.locator('footer summary').click()
    await expect(download).toBeVisible()
  })

  test('the panel is as wide as you drag it, remembered after a reload; double-click goes back to the width that fits', async ({ page, seed }) => {
    await page.setViewportSize({ width: 1600, height: 800 })
    await openPack(page, seed.packs[MODELS], MODELS, '&sort=name')
    await tile(page, 'Crate').first().click()
    const panel = page.getByRole('complementary', { name: 'Asset details' })
    await expect(panel).toBeVisible()
    const handle = page.getByRole('separator', { name: 'Resize the details panel' })
    const width = async () => (await panel.boundingBox())!.width
    const fits = await width()

    const box = (await handle.boundingBox())!
    await page.mouse.move(box.x + box.width / 2, box.y + 200)
    await page.mouse.down()
    await page.mouse.move(box.x - 150, box.y + 200, { steps: 6 })
    await page.mouse.move(box.x - 300, box.y + 200, { steps: 6 })
    await page.mouse.up()
    const wide = await width()
    expect(wide).toBeGreaterThan(fits + 200)
    // The grid gives up whole columns: nothing spills sideways.
    expect(await page.locator('.main').evaluate((el) => el.scrollWidth - el.clientWidth)).toBeLessThanOrEqual(0)

    await page.reload()
    await expect(panel).toBeVisible()
    await expect.poll(width).toBeCloseTo(wide, -1)

    await handle.dblclick()
    await expect.poll(width).toBeCloseTo(fits, -1)
  })

  test('full page: an asset can open over the results, big preview beside the details, and stays that way', async ({ page, api }) => {
    // Software WebGL on CI draws the model slowly, and this opens it three times.
    test.slow()
    await page.setViewportSize({ width: 1500, height: 900 })
    const name = `E2E Page ${unique()}`
    const { obj, mtl, texture } = crate()
    const pack = await uploadPack(api, name, [
      { relpath: 'crate.obj', data: obj },
      { relpath: 'crate.mtl', data: mtl },
      { relpath: 'crate_diffuse.png', data: texture },
    ])
    await waitReady(api, [pack.id])
    await openPack(page, pack.id, name, '&sort=name')
    await tile(page, 'Crate').first().click()

    const panel = page.getByRole('complementary', { name: 'Asset details' })
    const heading = panel.getByRole('heading', { level: 2 })
    await expect(heading).toHaveText('Crate')
    await panel.getByRole('button', { name: 'Show full page' }).click()

    // It covers the filters and the grid, and the model is shown big (once the layout has settled).
    await expect(tile(page, 'Crate').first()).toBeHidden()
    const box = async (l: Locator) => (await l.boundingBox()) ?? { width: 0, height: 0 }
    await expect.poll(async () => (await box(panel)).width).toBeGreaterThan(1400)
    const stage = panel.locator('.stagecol canvas').first()
    await expect.poll(async () => (await box(stage)).width).toBeGreaterThan(700)
    await expect.poll(async () => (await box(stage)).height).toBeGreaterThan(450)
    await page.screenshot({ path: process.env.HOARD_SHOTS ? `${process.env.HOARD_SHOTS}/page-model.png` : undefined })

    // Left and right step through the results without the grid.
    await page.keyboard.press('ArrowRight')
    await expect(heading).not.toHaveText('Crate')
    await page.keyboard.press('ArrowLeft')
    await expect(heading).toHaveText('Crate')

    // The choice is remembered.
    await page.reload()
    await expect(heading).toHaveText('Crate')
    await expect(panel.getByRole('button', { name: 'Show in a side panel' })).toBeVisible()
    await expect(tile(page, 'Crate').first()).toBeHidden()

    // Escape brings the results back; the side panel is a click away.
    await page.keyboard.press('Escape')
    await expect(panel).toBeHidden()
    await expect(tile(page, 'Crate').first()).toBeVisible()
    await tile(page, 'Crate').first().click()
    await panel.getByRole('button', { name: 'Show in a side panel' }).click()
    await expect(tile(page, 'Crate').first()).toBeVisible()
    await expect.poll(async () => (await box(panel)).width).toBeLessThan(700)
  })
})
