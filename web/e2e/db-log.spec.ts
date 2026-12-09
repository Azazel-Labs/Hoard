import { expect, test } from './support/test'

// Settings → Performance: the database's log is emptied once it's grown past a size.
test.describe('database log', () => {
  test('the size the log is emptied at saves, and too small a one is refused', async ({ page }) => {
    await page.goto('/#settings/performance')
    const size = page.getByLabel('Database log')
    await expect(size).toHaveValue('256 MB')
    const saved = () =>
      page.evaluate(async () => (await (await fetch('/api/admin/settings')).json()).options.db_log_limit_mb.value)

    try {
      await size.fill('512 MB')
      await size.press('Enter')
      await expect.poll(saved).toBe(512)
      await page.reload()
      await expect(page.getByLabel('Database log')).toHaveValue('512 MB')

      await page.getByLabel('Database log').fill('10 MB')
      await page.getByLabel('Database log').press('Enter')
      await expect(page.getByText(/Database log: at least 64(\.0)? MB, or 0 for never/)).toBeVisible()
      expect(await saved()).toBe(512)
    } finally {
      // Other tests share the server: leave the setting as it was.
      await page.evaluate(() =>
        fetch('/api/admin/settings', {
          method: 'PUT',
          headers: { 'Content-Type': 'application/json', 'X-Hoard': '1' },
          body: JSON.stringify({ db_log_limit_mb: null }),
        }),
      )
    }
  })
})
