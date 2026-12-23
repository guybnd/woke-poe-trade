// The app around the price check, as on a fresh profile. Only what needs a
// page or a network is stood in for.
import fs from 'fs'
import path from 'path'

const RENDERER = path.resolve(__dirname, '../../../../renderer')

export const ipc = { Host: { proxy: async () => new Response('{}') } }

const widget = { apiLatencySeconds: 2, accountName: '', widgets: [], woke: { off: [] } }
export const config = {
  AppConfig: () => widget,
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {},
  saveConfig: () => {},
  saveConfigQuietly: () => {},
  configReplaced: new Set(),
  beforeQuitSave: new Set(),
  onConfigTaken: () => {},
  updateConfig: () => {},
  rootFontPx: () => 16
}

export interface MenuItem {
  separator?: boolean
  heading?: string
  label?: string
  value?: string
  note?: string
  checked?: boolean
  switch?: true
  action?: () => void
}
/** What the last right-click opened. */
export const opened: { items: MenuItem[] } = { items: [] }
// The window parts need a page; nothing here draws one.
const uiNames = [...fs.readFileSync(path.join(RENDERER, 'src/web/woke/ui/index.ts'), 'utf-8').matchAll(/^export \{ (.+) \}/gm)]
  .flatMap(m => m[1].split(', ').map(n => n.replace(/^default as /, '')))
export const ui = {
  ...Object.fromEntries(uiNames.map(n => [n, {}])),
  openMenu: (_at: unknown, items: MenuItem[]) => { opened.items = items },
  refreshMenu: () => {},
  copyText: async () => true,
  toast: () => {}
}
