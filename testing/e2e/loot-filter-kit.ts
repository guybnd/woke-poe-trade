// What the loot filter specs (loot-filter-*.spec.ts) share: a NeverSink filter
// in a temp filter folder, the widget, and the editor's hotkey.
import fs from 'fs'
import os from 'os'
import path from 'path'
import { expect, FIXTURES } from './harness'
import type { FakeApp, Overlay } from './harness'

export const FILTER = process.env.WOKE_FILTER_FIXTURE ?? path.join(FIXTURES, 'filters', 'neversink-sample.filter')

export function filterFolder (): string {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.copyFileSync(FILTER, path.join(dir, 'NeverSink.filter'))
  return dir
}

export const lootFilter = (folder: string) => ({
  wmType: 'woke-loot-filter',
  wmFlags: ['invisible-on-blur'],
  sampleHotkey: 'Alt + F',
  editorHotkey: 'Alt + Shift + F',
  folder,
  sourceName: 'NeverSink.filter'
})

// The editor's hotkey registers once the widget has mounted; on a busy CI
// machine that can take a few seconds.
export async function openEditor (overlay: Overlay, fakeApp: FakeApp) {
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+Shift+F')
  await overlay.pressHotkey('Alt + Shift + F')
}

// Kingmaker comes from a vendor recipe, so the filter's prices skip it: make
// Debeon's Dirge the valuable Despot Axe unique and Kingmaker the trash one.
export async function despotAxeWorthIt (overlay: Overlay) {
  const body = fs.readFileSync(path.join(FIXTURES, 'http/poe.ninja/poe1/api/economy/current/dense/overviews.json'), 'utf8')
    .replace(`"name":"Kingmaker","chaos":91,`, `"name":"Kingmaker","chaos":1,`)
    .replace(`"name":"Debeon's Dirge","chaos":1,`, `"name":"Debeon's Dirge","chaos":91,`)
  await overlay.page.route('**/dense/overviews*', (route) => route.fulfill({ contentType: 'application/json', body }))
}

// A notice to find on the dock card, whatever the prices say: a change whose
// rule the filter doesn't have.
export const ORPHAN_EDIT = [{ kind: 'visibility', type: 'no-such-group', tier: 't1', visibility: 'Hide', id: 1 }]

// A window made taller than a tab's usual height: the tab's list fills it, no
// blank band under it (Prices drew a few rows, then empty floor). A window
// never resized keeps a short tab short.
// The History tab's list (a short tab with no changes yet).
export const buildGap = (page: Overlay['page']) => page.locator('[data-filter-history-tab]').evaluate(list => {
  const body = list.parentElement!
  return Math.round(body.getBoundingClientRect().bottom - list.getBoundingClientRect().bottom)
})

export const tabGap = (page: Overlay['page'], inTab: string) => page.getByText(inTab, { exact: true }).first().evaluate(el => {
  const list = el.closest('.w-scroll')!
  const body = list.parentElement!
  return Math.round(body.getBoundingClientRect().bottom - list.getBoundingClientRect().bottom)
})

// The price check's filter chip: its Fix menu goes to the rule or changes it
// there, never in one click; an item the filter shows gets just an icon.
export function kaomFilter (hidden: boolean) {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), [
    '# NeverSink test',
    'Show # $type->currency $tier->t1',
    '\tBaseType == "Chaos Orb"',
    '',
    `${hidden ? 'Hide' : 'Show'} # $type->uniques $tier->t3`,
    '\tRarity Unique',
    '\tBaseType == "Glorious Plate"',
    ''
  ].join('\r\n'))
  return folder
}

export const ownRule = (base: string, vis: 'Show' | 'Hide') => new RegExp(`${vis} # \\$type->woke->own [^\\n]*\\n(\\t[^\\n]*\\n)*\\tBaseType == "${base}"`)

