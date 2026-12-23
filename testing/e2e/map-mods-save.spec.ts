// Map mods page: the stash search sits above the rewards, and Save can
// overwrite one of the tab's saved searches. Runs against the fake game.
import { test, expect } from './harness'

type Entry = { name: string, text: string }

test('stash search comes first, and Save overwrites a picked saved search', async ({ overlay }) => {
  await overlay.boot({ overlayActive: true, widgets: [{ wmType: 'woke-map-mods', wmWants: 'show' }] })
  const panel = overlay.widget('woke-map-mods')

  const stash = await panel.getByTestId('map-stash-search').boundingBox()
  const rewards = await panel.getByTestId('map-rewards-table').boundingBox()
  expect(stash!.y).toBeLessThan(rewards!.y)

  await panel.getByRole('button', { name: /Save…/ }).click()
  const name = panel.getByLabel('Name in the Regex library')
  await name.fill('T16 juice')
  await name.press('Enter')
  const saved = () => (overlay.savedWidget('woke-regex-library')?.entries ?? []) as Entry[]
  await expect.poll(() => saved().filter(e => e.name === 'T16 juice').length).toBe(1)
  const before = saved().find(e => e.name === 'T16 juice')!.text

  // A different search, saved over the first one.
  await panel.getByPlaceholder(/Filter \d+ map mods/).fill('Buffs on Players expire')
  await panel.getByText('Buffs on Players expire #% faster').locator('..').locator('[data-map-rate]').click()
  await panel.getByRole('button', { name: /Save…/ }).click()
  await panel.getByRole('button', { name: 'Saved searches' }).click()
  await panel.getByRole('option', { name: /T16 juice/ }).click()
  await expect(name).toHaveValue('T16 juice')
  await expect(panel.getByText('Replaces the search saved as "T16 juice".', { exact: false })).toBeVisible()
  await overlay.snap('map mods save overwrite')
  await panel.getByRole('button', { name: 'Overwrite' }).click()

  await expect.poll(() => saved().filter(e => e.name === 'T16 juice').map(e => e.text === before)).toEqual([false])
  await expect(panel.getByText(/No unique text found/)).toHaveCount(0)
})

test('the saved searches unfold at full height, so scrolling meanwhile moves no row', async ({ overlay }) => {
  await overlay.boot({ overlayActive: true, widgets: [{ wmType: 'woke-map-mods', wmWants: 'show' }] })
  const panel = overlay.widget('woke-map-mods')
  await panel.getByRole('button', { name: /Save…/ }).click()
  await expect(panel.getByRole('button', { name: 'Saved searches' })).toBeVisible()
  await overlay.motionDone()
  // Reads the list on its first frame, while the card is still opening.
  const first = await panel.getByRole('button', { name: 'Saved searches' }).evaluate(async (btn) => {
    (btn as HTMLElement).click()
    let list: HTMLElement | null = null
    while (!list) {
      await new Promise(resolve => requestAnimationFrame(resolve))
      list = document.querySelector('[role="listbox"][aria-label="Saved searches to overwrite"]')
    }
    const gliding = list.parentElement!.getAnimations().some(a => a.playState === 'running')
    list.lastElementChild!.scrollIntoView({ block: 'nearest' })
    return { gliding, height: list.clientHeight, full: list.scrollHeight, scrolled: list.scrollTop }
  })
  expect(first.gliding).toBe(true)
  expect(first.height).toBe(first.full)
  expect(first.scrolled).toBe(0)
})
