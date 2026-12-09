import { expect, test } from './support/test'

// Settings → Performance: background jobs past the first can wait for free memory, so Hoard leaves room for other
// work on the same computer.
test.describe('jobs and free memory', () => {
  test('further jobs can wait for a share of memory to be free, and it saves', async ({ page }) => {
    await page.goto('/#settings/performance')
    const mode = page.getByLabel('More than one job')
    await expect(mode).toHaveValue('off')
    const percent = page.getByLabel('% of memory free, to start each job past the first')
    await expect(percent).toHaveCount(0)

    try {
      await mode.selectOption('on')
      await expect(percent).toHaveValue('20')
      await percent.fill('35')
      await percent.press('Enter')
      await expect
        .poll(async () =>
          page.evaluate(async () => (await (await fetch('/api/admin/settings')).json()).options.workers_free_memory.value),
        )
        .toBe(35)

      await page.reload()
      await expect(page.getByLabel('More than one job')).toHaveValue('on')
      await expect(percent).toHaveValue('35')

      // Back to starting as many as Workers allows: the percent box goes.
      await page.getByLabel('More than one job').selectOption('off')
      await expect(percent).toHaveCount(0)
    } finally {
      // Other tests share the server: leave the setting as it was.
      await page.evaluate(() =>
        fetch('/api/admin/settings', {
          method: 'PUT',
          headers: { 'Content-Type': 'application/json', 'X-Hoard': '1' },
          body: JSON.stringify({ workers_free_memory: null }),
        }),
      )
    }
  })
})
