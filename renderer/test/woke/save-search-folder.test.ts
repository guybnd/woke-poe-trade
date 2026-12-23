// The save box beside a Trade button: a saved search in no folder stays there
// when it is renamed. Both games' lists.
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createSSRApp, h, nextTick, reactive } from 'vue'
import { renderToString } from 'vue/server-renderer'
import type { TradeSearchesWidget } from '@/web/woke/trade-searches/widget'

const app = vi.hoisted(() => ({ widget: null as unknown, poe2: false }))
vi.mock('@/web/Config', () => ({ AppConfig: () => app.widget, saveConfig: () => {} }))
vi.mock('@/web/woke/ui', () => ({ WButton: {}, WKbd: {}, gameIcon: () => null, mechanicIcon: () => ({ src: '' }) }))
vi.mock('@/web/woke/trade-searches/game-list', () => ({ gameList: (w: TradeSearchesWidget) => app.poe2 ? w.poe2 : w }))
vi.stubGlobal('window', { addEventListener () {}, removeEventListener () {} })
const { default: SaveSearchButton } = await import('@/web/woke/trade-searches/SaveSearchButton.vue')

const URL_1 = 'https://www.pathofexile.com/trade/search/Standard/abc'
const entry = (category: string) => ({ id: 1, name: 'Old', url: URL_1, category, tags: [], notes: '', hotkeyOverlay: null, hotkeyExternal: null })
interface Box { toggle: () => Promise<void>, save: () => void, startNewFolder: () => void, name: { value: string }, folder: { value: string }, blankFolder: { value: string } }

async function open (link = URL_1): Promise<Box> {
  let box: Box | null = null
  const comp = SaveSearchButton as unknown as { setup: (p: unknown, c: unknown) => Box }
  await renderToString(createSSRApp({ setup () { box = comp.setup({ getLink: () => link }, { emit () {}, expose () {}, attrs: {}, slots: {} }); return () => h('i') } }))
  await box!.toggle()
  await nextTick()
  return box!
}

for (const poe2 of [false, true]) {
  describe(`the save box, ${poe2 ? 'PoE 2' : 'PoE 1'}`, () => {
    const list = () => { const w = app.widget as TradeSearchesWidget; return poe2 ? w.poe2! : w }
    const start = (category: string, lastFolder?: string) => {
      const own = { entries: [entry(category)], folders: [{ name: 'Gems' }], lastFolder }
      app.widget = reactive(poe2 ? { entries: [], poe2: own } : own)
    }
    beforeEach(() => { app.poe2 = poe2 })

    it('renaming a search in no folder keeps it in none', async () => {
      start('', 'Gems')
      const box = await open()
      box.name.value = 'New name'
      box.save()
      expect(list().entries).toEqual([{ ...entry(''), name: 'New name' }])
      expect(list().lastFolder).toBe('Gems')
    })
    it('a folder picked while renaming moves it', async () => {
      start('')
      const box = await open()
      box.folder.value = 'Gems'
      box.save()
      expect(list().entries[0].category).toBe('Gems')
    })
    it('a new search, or one in a folder, with the New box left empty goes to the price check\'s folder', async () => {
      start('Gems')
      const box = await open()
      box.startNewFolder()
      box.save()
      expect(list().entries[0].category).toBe('Saved from price check')
      const other = await open('https://www.pathofexile.com/trade/search/Standard/new')
      other.startNewFolder()
      other.save()
      expect(list().entries.map(e => e.category)).toEqual(['Saved from price check', 'Saved from price check'])
    })
  })
}
