import { test, expect } from './support/test'
interface StoreSelection { items: string[]; reimport: string[] }

test('store wizard selects new items and requires explicit replacement; progress moves inside an item', async ({ page }) => {
  const options = { resolution: 2, models: true, materials: true, hdris: true, folder: '' }
  const base = { connected: true, enabled: false, running: false, current: null, done: 0, total: 0, imported: 0, skipped: 0, failed: 0, problem: null, last_sync: null, waiting_editor: 0, progress: null, results: [] }
  const store: Record<string, unknown> = { ...base, id: 'polyhaven', name: 'Poly Haven', options }
  const legacyUnity = { ...base, id: 'unity', name: 'Unity Asset Store', options, connected: false }
  const fab = { ...base, name: 'Example', login_url: 'https://www.epicgames.com/' }
  const sent: StoreSelection[] = []
  await page.route('**/api/admin/stores**', async route => {
    const path = new URL(route.request().url()).pathname
    let value: unknown = [store, legacyUnity]
    if (path.endsWith('/library')) value = [
      { id: 'old', title: 'Previously imported tree', imported: true, pack: 'existing-pack' },
      { id: 'deleted', title: 'Deleted old pack', imported: true, pack: null },
      { id: 'new', title: 'New stone', imported: false, pack: null },
    ]
    else if (path.endsWith('/import')) {
      sent.push(route.request().postDataJSON() as StoreSelection)
      store.enabled = true; store.running = true; store.total = 3; store.current = 'Previously imported tree'
      store.progress = { phase: 'download', file: 'Textures/Bark.uasset', bytes: 1048576, files_done: 2, files_total: 30, elapsed: 12, idle: 0 }
      value = [store]
    } else if (path.endsWith('/fab')) value = fab
    await route.fulfill({ json: value })
  })
  await page.goto('/#settings/adding')
  const panel = page.locator('[data-store="polyhaven"]')
  await expect(panel).toBeVisible()
  await expect(page.locator('[data-store="unity"]')).toHaveCount(0)
  await panel.getByRole('button', { name: 'Choose items', exact: true }).click()
  const wizard = panel.locator('[data-wizard]')
  await expect(wizard.getByRole('checkbox', { name: 'New stone' })).toBeChecked()
  await expect(wizard.getByRole('checkbox', { name: 'Previously imported tree' })).not.toBeChecked()
  await expect(wizard.getByRole('checkbox', { name: 'Deleted old pack' })).not.toBeChecked()
  expect(sent).toHaveLength(0)
  await wizard.getByRole('button', { name: 'Select all 3' }).click()
  await wizard.getByRole('button', { name: 'Select new', exact: true }).click()
  await expect(wizard.getByRole('checkbox', { name: 'Deleted old pack' })).not.toBeChecked()
  await wizard.getByRole('button', { name: 'Select all 3' }).click()
  await wizard.getByRole('button', { name: 'Review import', exact: true }).click()
  await expect(wizard.getByRole('button', { name: 'Import selected' })).toBeDisabled()
  await wizard.getByRole('checkbox', { name: /Reimport the selected/ }).check()
  await panel.evaluate(el => el.scrollIntoView({ block: 'start' }))
  await page.screenshot({ path: '../target/store-import-review.png' })
  await wizard.getByRole('button', { name: 'Import selected' }).click()
  await expect(wizard).toHaveCount(0)
  expect(sent).toEqual([{ items: ['old', 'deleted', 'new'], reimport: ['old', 'deleted'] }])
  await expect(panel.getByText('Textures/Bark.uasset')).toBeVisible()
  await expect(panel.getByText('Items: 0 / 3', { exact: true })).toBeVisible()
  await expect(panel.getByText(/1.0 MB/)).toContainText('2 of 30 files')
  await panel.evaluate(el => el.scrollIntoView({ block: 'start' }))
  await page.screenshot({ path: '../target/store-import-progress.png' })
})


test('connecting a public store does not schedule imports and import requires a valid selection', async ({ api }) => {
  const connected = await api.post('/api/admin/stores/ambientcg/connect', { data: { options: { models: true, materials: false, hdris: false, resolution: 2, folder: '' } } })
  expect(connected.ok()).toBeTruthy()
  const status = (await connected.json() as Array<Record<string, unknown>>).find(s => s.id === 'ambientcg')!
  expect(status.connected).toBe(true)
  expect(status.enabled).toBe(false)
  expect(status.running).toBe(false)
  const empty = await api.post('/api/admin/stores/ambientcg/import', { data: { items: [] } })
  expect(empty.status()).toBe(400)
  const unrelated = await api.post('/api/admin/stores/ambientcg/import', { data: { items: ['a'], reimport: ['b'] } })
  expect(unrelated.status()).toBe(400)
  const disconnected = await api.delete('/api/admin/stores/ambientcg')
  expect(disconnected.ok()).toBeTruthy()
})
