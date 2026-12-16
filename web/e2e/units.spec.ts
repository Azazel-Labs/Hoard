import { TEXTURES } from './support/seed'
import { assetCount, expect, openPack, test, tile, unique } from './support/test'

interface Unit {
  id: string
  name: string
  member_count: number
  members?: { asset_id: string; role: string; label: string | null }[]
}

test.describe('units', () => {
  test('make one with roles from the side panel, browse it, see it in the history', async ({ page, api, seed }) => {
    // A failed attempt leaves its unit, and Brick wall and Grass ground in it, so the retry would find
    // "Add to another unit": start from neither being in one.
    for (const u of (await (await api.get('/api/units')).json()) as Unit[]) {
      if (u.name.startsWith('E2E Unit ')) await api.delete(`/api/units/${u.id}`)
    }
    const name = `E2E Unit ${unique()}`
    await openPack(page, seed.packs[TEXTURES], TEXTURES, '&sort=name')
    const panel = page.getByRole('complementary', { name: 'Asset details' })
    const picker = page.getByRole('dialog', { name: 'Units' })

    // A skin, labeled, into a new unit.
    await tile(page, 'Brick wall').click()
    await panel.getByRole('button', { name: 'Add to unit' }).click()
    await picker.getByRole('combobox').selectOption('skin')
    await picker.getByLabel('Which skin or variant').fill('Red')
    await picker.getByLabel('Find or name a unit').fill(name)
    await picker.getByRole('button', { name: 'Create' }).click()
    await expect(panel.getByRole('button', { name, exact: true })).toBeVisible()
    await expect(panel.getByText('Skin · red')).toBeVisible()

    // Another asset as its main one, into the unit that's there now.
    await tile(page, 'Grass ground').click()
    await expect(panel.getByRole('heading', { name: 'Grass ground' })).toBeVisible()
    await panel.getByRole('button', { name: 'Add to unit' }).click()
    await picker.getByRole('combobox').selectOption('main')
    await picker.getByLabel('Find or name a unit').fill(name)
    await picker.getByRole('menuitem', { name: new RegExp(name) }).click()
    await expect(panel.getByRole('button', { name, exact: true })).toBeVisible()

    // The sidebar lists it with its count; picking it shows its page and narrows the results to its members.
    const side = page.getByRole('complementary', { name: 'Filters' })
    const entry = side.getByRole('button', { name: new RegExp(`^${name}\\s*2$`) })
    await expect(entry).toBeVisible()
    await entry.click()
    await expect(entry).toHaveAttribute('aria-pressed', 'true')
    await expect(page.getByText(`unit:${name}`)).toBeVisible()
    await expect(assetCount(page)).toHaveText('2 assets')
    const header = page.locator('.unitpage')
    await expect(header.getByRole('heading', { name, exact: true })).toBeVisible()
    await expect(header.getByRole('heading', { name: 'Main' })).toBeVisible()
    await expect(header.getByRole('heading', { name: 'Skin red' })).toBeVisible()

    // Joining is in the asset's history.
    await tile(page, 'Brick wall').click()
    await panel.getByText('History').click()
    await expect(panel.getByText(`Added to ${name} as Skin (red)`)).toBeVisible()

    // One main member a unit: a second is refused, and nothing of that request is kept.
    const unit = ((await (await api.get('/api/units')).json()) as Unit[]).find((u) => u.name === name)!
    const brick = (await (await api.get(`/api/units/${unit.id}`)).json()) as Unit
    const skin = brick.members!.find((m) => m.role === 'skin')!
    const clash = await api.post(`/api/units/${unit.id}/assets`, {
      data: { remove: [], add: [{ asset: skin.asset_id, role: 'main' }] },
    })
    expect(clash.status()).toBe(409)
    // A name is one unit's, whatever its case.
    const twin = await api.post('/api/units', { data: { name: name.toUpperCase() } })
    expect(twin.status()).toBe(409)

    // Taking it out from the unit's page leaves the other.
    await header.getByRole('button', { name: `Take Brick wall out of ${name}` }).click()
    await expect
      .poll(async () => ((await (await api.get(`/api/units/${unit.id}`)).json()) as Unit).member_count)
      .toBe(1)
    await expect(assetCount(page)).toHaveText('1 asset')
    await api.delete(`/api/units/${unit.id}`)
  })

  test('make one from an asset, and search by unit and role', async ({ page, api, seed }) => {
    await openPack(page, seed.packs[TEXTURES], TEXTURES, '&sort=name')
    const panel = page.getByRole('complementary', { name: 'Asset details' })
    // Not an asset the test above puts in a unit: the two run at once, and while this one's unit stood, that one's
    // panel offered "Add to another unit" instead of "Add to unit".
    await tile(page, 'Stone tile').click()
    await expect(panel.getByRole('heading', { name: 'Stone tile' })).toBeVisible()
    await panel.getByRole('button', { name: 'Make a unit from this' }).click()
    const toast = page.getByRole('status').filter({ hasText: /Made the unit Stone tile/ })
    await expect(toast).toBeVisible()

    const made = ((await (await api.get('/api/units')).json()) as Unit[]).find((u) => u.name.startsWith('Stone tile'))!
    expect(made.member_count).toBe(1)
    const total = async (roles: string) =>
      ((await (await api.get(`/api/assets?unit=${encodeURIComponent(made.name)}&roles=${roles}`)).json()) as { total: number }).total
    expect(await total('main')).toBe(1)
    expect(await total('skin')).toBe(0)
    await api.delete(`/api/units/${made.id}`)
  })
})
