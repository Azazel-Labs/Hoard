// Real Vue panels and API client; all account requests are intercepted locally.
import assert from 'node:assert/strict'
import { fileURLToPath } from 'node:url'
import { chromium, expect } from '@playwright/test'
import { createServer } from 'vite'

const root = fileURLToPath(new URL('..', import.meta.url))
const server = await createServer({ root, server: { host: '127.0.0.1', port: 0 }, plugins: [{
  name: 'store-test-page',
  configureServer(server) {
    server.middlewares.use('/__stores-test', async (_req, res) => {
      res.setHeader('Content-Type', 'text/html')
      res.end(await server.transformIndexHtml('/__stores-test', `<div id="app"></div><script type="module">
        import { createApp } from 'vue';
        import StoreAccounts from '/src/components/StoreAccounts.vue';
        createApp(StoreAccounts).mount('#app');
      </script>`))
    })
  },
}] })
await server.listen()
const browser = await chromium.launch()
try {
  const page = await browser.newPage()
  const errors: string[] = []
  page.on('pageerror', error => errors.push(error.message))
  const statuses = ['itch', 'polyhaven', 'ambientcg', 'blenderkit', 'unity'].map(id => ({
    id, name: id, connected: false, enabled: false, running: false,
    options: { resolution: 2, models: true, materials: true, hdris: true, folder: '/test/Unity/Asset Store-5.x' },
    current: null as string | null, done: 0, total: 0, last_sync: null,
    imported: 0, skipped: 0, failed: 0, problem: null, waiting_editor: 0,
  }))
  const calls: string[] = []
  const bodies = new Map<string, any>()
  let reject = true
  await page.route('**/api/admin/stores**', async route => {
    const req = route.request(), url = new URL(req.url()), parts = url.pathname.split('/')
    assert.equal(req.headers()['x-hoard'], '1')
    assert.equal(url.search, '')
    const id = parts[4], action = req.method() === 'DELETE' ? 'disconnect' : parts[5]
    if (id) {
      const s = statuses.find(s => s.id === id)!
      assert(s)
      calls.push(`${id}:${action}`)
      if (action === 'connect') {
        bodies.set(id, req.postDataJSON())
        if (id === 'itch' && reject) { await route.fulfill({ status: 400, json: { error: 'Test invalid key' } }); return }
        s.connected = true; s.enabled = true; s.running = true; s.current = `${id} pack`; s.total = 3; s.done = 1
        s.options = req.postDataJSON().options
      } else if (action === 'pause') { s.enabled = false; s.running = false }
      else if (action === 'sync') { s.enabled = true; s.running = true }
      else if (action === 'disconnect') { s.connected = false; s.enabled = false; s.running = false }
    }
    await route.fulfill({ json: statuses })
  })
  const address = server.httpServer!.address()
  assert(address && typeof address === 'object')
  await page.goto(`http://127.0.0.1:${address.port}/__stores-test`)
  await expect(page.locator('[data-store]')).toHaveCount(5)
  const itch = page.locator('[data-store="itch"]')
  const key = itch.locator('input[type="password"]')
  await key.fill('fake-account-key')
  await itch.getByRole('button', { name: 'Start importing' }).click()
  await expect(key).toHaveValue('')
  await expect(key).toBeEnabled()
  reject = false
  for (const id of ['itch', 'polyhaven', 'ambientcg', 'blenderkit', 'unity']) {
    const panel = page.locator(`[data-store="${id}"]`)
    if (id === 'itch' || id === 'blenderkit') {
      await panel.locator('input[type="password"]').fill('fake-account-key')
      await expect(panel.getByRole('link')).toHaveAttribute('rel', 'noopener noreferrer')
    } else await expect(panel.locator('input[type="password"]')).toHaveCount(0)
    if (id === 'polyhaven' || id === 'ambientcg') {
      await panel.getByLabel('Resolution', { exact: true }).selectOption('4')
      await panel.getByLabel('Models', { exact: true }).uncheck()
    }
    await panel.getByRole('button', { name: 'Start importing' }).click()
    await expect(panel.getByRole('progressbar')).toHaveAttribute('value', '1')
    const sync = panel.getByRole('button', { name: 'Sync now', exact: true })
    await expect(sync).toBeDisabled()
    await panel.getByRole('button', { name: 'Pause sync' }).click()
    await expect(sync).toBeEnabled()
    await sync.click()
    await expect(panel.getByRole('progressbar')).toBeVisible()
    await panel.getByRole('button', { name: 'Disconnect', exact: true }).click()
    if (id === 'itch' || id === 'blenderkit') await expect(panel.locator('input[type="password"]')).toHaveValue('')
    assert(calls.includes(`${id}:pause`) && calls.includes(`${id}:sync`) && calls.includes(`${id}:disconnect`))
  }
  assert.equal(bodies.get('polyhaven').options.resolution, 4)
  assert.equal(bodies.get('ambientcg').options.models, false)
  assert.equal(bodies.get('unity').options.folder, '/test/Unity/Asset Store-5.x')
  assert.equal(bodies.get('itch').token, 'fake-account-key')
  assert.equal(bodies.get('polyhaven').token, '')
  assert.deepEqual(errors, [])
  console.log('All five store panels: configuration, secret clearing, failures, progress, pause, resume and disconnect passed.')
} finally {
  await browser.close()
  await server.close()
}
