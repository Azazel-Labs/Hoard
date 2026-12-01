// Isolated account-panel regression: real Vue/API client, fake responses, no Epic connection.
import assert from 'node:assert/strict'
import { fileURLToPath } from 'node:url'
import { chromium, expect } from '@playwright/test'
import { createServer } from 'vite'

const root = fileURLToPath(new URL('..', import.meta.url))
const server = await createServer({ root, server: { host: '127.0.0.1', port: 0 }, plugins: [{
  name: 'fab-test-page',
  configureServer(server) {
    server.middlewares.use('/__fab-test', async (_req, res) => {
      res.setHeader('Content-Type', 'text/html')
      res.end(await server.transformIndexHtml('/__fab-test', `<div id="app"></div><script type="module">
        import { createApp } from 'vue';
        import FabAccount from '/src/components/FabAccount.vue';
        createApp(FabAccount).mount('#app');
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
  let status = { connected: false, name: null as string | null,
    login_url: 'https://www.epicgames.com/id/login', enabled: false, running: false,
    last_sync: null, current: null as string | null, done: 0, total: 0,
    imported: 0, skipped: 0, failed: 0, problem: null, waiting_editor: 0 }
  const calls: string[] = []
  let submitted = ''
  let refuse = false
  await page.route('**/api/admin/stores/fab**', async route => {
    const request = route.request()
    const url = new URL(request.url())
    const action = request.method() === 'DELETE' ? 'disconnect' : url.pathname.split('/').at(-1)!
    calls.push(action)
    assert.equal(request.headers()['x-hoard'], '1')
    assert.equal(url.search, '')
    if (action === 'connect') {
      submitted = request.postDataJSON().code
      if (refuse) { await route.fulfill({ status: 400, json: { error: 'Sign-in expired.' } }); return }
      status = { ...status, connected: true, name: 'Test account', enabled: true,
        running: true, current: 'Test pack', total: 4, done: 1, waiting_editor: 2 }
    } else if (action === 'pause') status = { ...status, enabled: false, running: false }
    else if (action === 'sync') status = { ...status, enabled: true, running: true }
    else if (action === 'disconnect') status = { ...status, connected: false, enabled: false, running: false }
    await route.fulfill({ json: status })
  })
  const address = server.httpServer!.address()
  assert(address && typeof address === 'object')
  await page.goto(`http://127.0.0.1:${address.port}/__fab-test`)
  await expect(page.getByRole('link', { name: 'Sign in with Epic' })).toHaveAttribute('rel', 'noopener noreferrer')
  const input = page.locator('#fab-code')
  await expect(input).toHaveAttribute('type', 'password')
  const fake = JSON.stringify({ authorizationCode: 'fakecodefakecodefakecodefakecode' })
  await input.fill(fake)
  await page.getByRole('button', { name: 'Finish', exact: true }).click()
  await expect(page.getByText('Test pack', { exact: true })).toBeVisible()
  assert.equal(submitted, fake)
  await expect(page.getByRole('progressbar')).toHaveAttribute('value', '1')
  await expect(page.locator('code')).toContainText('hoard unreal-worker')
  const sync = page.getByRole('button', { name: 'Sync now', exact: true })
  await expect(sync).toBeDisabled()
  await page.getByRole('button', { name: 'Pause sync', exact: true }).click()
  await expect(sync).toBeEnabled()
  await sync.click()
  await expect(page.getByRole('progressbar')).toBeVisible()
  await page.getByRole('button', { name: 'Sign out', exact: true }).click()
  await expect(input).toHaveValue('')
  refuse = true
  await input.fill(fake)
  await page.getByRole('button', { name: 'Finish', exact: true }).click()
  await expect(input).toHaveValue('')
  await expect(input).toBeEnabled()
  assert(calls.includes('pause') && calls.includes('sync') && calls.includes('disconnect'))
  assert.deepEqual(errors, [])
  console.log('Fab panel: connect, progress, pause, sync, disconnect, and failed-login clearing passed.')
} finally {
  await browser.close()
  await server.close()
}
