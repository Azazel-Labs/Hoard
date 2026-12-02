import { test, expect } from './support/test'
import { mkdtemp, rm } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
interface ActivityItem { id: string; kind: string; label: string; detail?: string; progress?: number; state: string; since: string; stop?: string }

test('store downloads stay visible outside Settings, with cancellation and editor waits', async ({ page }) => {
  const now = new Date().toISOString()
  let items: ActivityItem[] = [
    { id: '18446744073709551614', kind: 'store_import', label: 'Fab · Imports', detail: 'Items: 0 / 192 · Urban Trash · Downloading… · Textures/Garbage.uasset · 3.1 GB · 641 of 898 files', progress: 641 / 898, state: 'running', since: now, stop: '/api/admin/stores/fab/pause' },
    { id: '18446744073709551613', kind: 'unreal_waiting', label: 'Previously imported trees', detail: '1,194 waiting for Unreal Editor', state: 'queued', since: now },
  ]
  await page.route('**/api/activity', route => route.fulfill({ json: { items, ai_tagging: 0 } }))
  await page.route('**/api/admin/stores/fab/pause', async route => {
    expect(route.request().method()).toBe('POST')
    items = [{ ...items[0]!, detail: 'Stopping…', progress: undefined, stop: undefined }, items[1]!]
    await route.fulfill({ json: {} })
  })
  await page.goto('/')
  await page.getByRole('button', { name: /^Background activity/ }).click()
  const list = page.getByRole('region', { name: 'Background activity' })
  await expect(list.getByText(/641 of 898 files/)).toBeVisible()
  await expect(list.getByText('Previously imported trees', { exact: true })).toBeVisible()
  await expect(list.getByText('71%', { exact: true })).toBeVisible()
  await expect(list.getByRole('button', { name: /Stop.*Previously imported trees/ })).toHaveCount(0)
  await page.screenshot({ path: '../target/store-background-activity.png' })
  await list.getByRole('button', { name: 'Stop “Fab · Imports”' }).click()
  await expect(list.getByText('Stopping…', { exact: true })).toBeVisible()
  await expect(list.getByRole('button', { name: 'Stop “Fab · Imports”' })).toHaveCount(0)
  items = items.slice(1)
  await page.evaluate(() => window.dispatchEvent(new Event('hoard-activity-changed')))
  await expect(list.getByText('Fab · Imports', { exact: true })).toHaveCount(0)
  await expect(list.getByText('Previously imported trees', { exact: true })).toBeVisible()
})

test('queued store imports register immediately; failed items persist in Issues', async ({ api }) => {
  const folder = await mkdtemp(join(tmpdir(), 'hoard-activity-'))
  const root = '/api/admin/stores/unity'
  try {
    expect((await api.post(`${root}/connect`, { data: { options: { folder, resolution: 2, models: true, materials: true, hdris: true } } })).ok()).toBe(true)
    expect((await api.post(`${root}/import`, { data: { items: ['missing-item'] } })).ok()).toBe(true)
    const activity = (await (await api.get('/api/activity')).json()).items as ActivityItem[]
    const entry = activity.find(i => i.kind === 'store_import' && i.label.startsWith('Unity'))!
    expect(entry).toBeDefined()
    expect(entry.id).toEqual(expect.any(String))
    expect(entry.stop).toBe(`${root}/pause`)
    expect((await api.post(entry.stop!)).ok()).toBe(true)
    await expect.poll(async () => ((await (await api.get('/api/activity')).json()).items as ActivityItem[]).filter(i => i.kind === 'store_import' && i.label.startsWith('Unity')).length).toBe(0)
    expect((await api.post(`${root}/import`, { data: { items: ['missing-item'] } })).ok()).toBe(true)
    await expect.poll(async () => {
      const stores = await (await api.get('/api/admin/stores')).json() as Array<{ id: string; failed: number }>
      return stores.find(s => s.id === 'unity')?.failed
    }).toBe(1)
    const issues = JSON.stringify(await (await api.get('/api/admin/issues')).json())
    expect(issues).toContain('store_import')
    expect(issues).toContain('item is no longer available')
    expect((await api.post('/api/admin/issues/dismiss', { data: { kind: 'store_import' } })).ok()).toBe(true)
  } finally {
    await api.delete(root)
    await rm(folder, { recursive: true, force: true })
  }
})
