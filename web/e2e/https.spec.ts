import { expect, test } from './support/test'

// Only looks: turning HTTPS on would change how the shared server answers every other test.
test.describe('Connection settings', () => {
  test.afterEach(async ({ page }) => {
    // Stop forwarding background activity polls before the API fixture is disposed.
    await page.unrouteAll({ behavior: 'ignoreErrors' })
  })

  test('separates this browser connection from Hoard’s own HTTPS', async ({ page }) => {
    await page.goto('/#settings/connection')
    await expect(page.getByRole('heading', { name: 'Connection', level: 2 })).toBeVisible()
    await expect(page.getByLabel('Public address')).toBeVisible()
    await expect(page.getByText('This browser is connected over HTTP.')).toBeVisible()
    await expect(page.getByText('Hoard’s own HTTPS is off.')).toBeVisible()
    const modes = page.getByRole('radiogroup', { name: 'HTTPS' })
    await expect(modes.getByRole('radio', { name: /^Off/ })).toBeChecked()
    await expect(modes.getByRole('radio', { name: /Hoard’s own certificate/ })).toBeVisible()
    await expect(page.getByRole('heading', { name: 'If you get locked out' })).toBeVisible()
  })

  for (const [native, forwarded] of [[false, false], [true, false], [true, true]]) {
    test(`HTTPS browser retains the correct scheme: native TLS=${native}, forwarded=${forwarded}`, async ({ page, api, baseURL }) => {
      // Serve the real app at a secure browser origin, with an HTTP upstream as a reverse proxy would.
      const direct = native && !forwarded
      let status = { ...(await (await api.get('/api/admin/https')).json()), on: true, mode: 'own', native_tls: native, via_proxy: forwarded, cert: null, covers_this_address: false, this_address: 'hoard-proxy.test' }
      await page.route(/^https?:\/\/hoard-proxy\.test\//, async route => {
        const request = route.request()
        const url = new URL(request.url())
        if (url.pathname === '/api/admin/https') {
          if (request.method() === 'PUT') status = { ...status, on: false, mode: 'off' }
          return route.fulfill({ json: status })
        }
        const response = await api.fetch(`${baseURL}${url.pathname}${url.search}`, {
          method: request.method(), data: request.postDataBuffer() ?? undefined,
          headers: { ...request.headers(), host: new URL(baseURL!).host, 'x-forwarded-proto': url.protocol.slice(0, -1) },
        })
        await route.fulfill({ response })
      })
      await page.goto('https://hoard-proxy.test/#settings/connection')
      await expect(page.getByText('This browser is connected over HTTPS.')).toBeVisible()
      const proxy = page.getByText('A proxy or tunnel provides HTTPS for this browser.')
      if (direct) await expect(proxy).toHaveCount(0)
      else {
        await expect(proxy).toBeVisible()
        await expect(page.getByText(/It doesn’t cover/)).toHaveCount(0)
      }
      await page.getByRole('radiogroup', { name: 'HTTPS' }).getByRole('radio', { name: /^Off/ }).check()
      await page.getByRole('button', { name: 'Apply', exact: true }).click()
      await expect(page.getByText('Hoard’s own HTTPS is off.')).toBeVisible()
      if (direct) await expect(page).toHaveURL('http://hoard-proxy.test/#settings/connection')
      else {
        // The old bug scheduled an HTTP downgrade after 800 ms.
        await page.waitForTimeout(1100)
        await expect(page).toHaveURL('https://hoard-proxy.test/#settings/connection')
        await expect(page.getByText('This browser is connected over HTTPS.')).toBeVisible()
      }
    })
  }

  test('no plain-http notice on this computer, where browsers treat http as secure', async ({ page }) => {
    await page.goto('/')
    await expect(page.getByLabel('Search assets')).toBeVisible()
    await expect(page.getByRole('note').filter({ hasText: 'This is plain http://' })).toHaveCount(0)
  })
})
