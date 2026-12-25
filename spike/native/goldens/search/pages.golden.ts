// The Settings window's pages and what each holds, for crates/search/data/pages-<game>.json.
import fs from 'fs'
import path from 'path'

it.each(['poe1', 'poe2'] as const)('writes the pages of %s', async (game) => {
  vi.resetModules()
  const Data = await import('@/assets/data')
  Data.useGameData(game)
  const g = await import('@/web/woke/game')
  g.activeGame.value = game
  g.hideForGame(game)
  const { PAGES, pageInGame, nameOf, descriptionOf, labelsOf } = await import('@/web/woke/settings/pages')
  // The stash reader's page joins once that is on (net-worth/enable.ts).
  const { addPage } = await import('@/web/woke/settings/pages')
  const reader = /addPage\(\{\n([\s\S]*?)\n {2}\}, '(\w+)'\)/.exec(fs.readFileSync(path.resolve(__dirname, '../../../../renderer/src/web/woke/net-worth/enable.ts'), 'utf8'))!
  // eslint-disable-next-line no-new-func
  addPage(new Function('poe2', 'NET_WORTH_MODULE', 'NET_WORTH_TYPE', `return {${reader[1]}}`)(() => game === 'poe2', undefined, 'woke-net-worth'), reader[2])
  PAGES.find(p => p.id === 'net-worth')!.modules = undefined
  const pages = PAGES.filter(pageInGame).map(p => ({ id: p.id, name: nameOf(p, game), about: descriptionOf(p, game), aliases: p.aliases ?? [], find: labelsOf(p, game), ...(p.id === 'net-worth' ? { reader: true } : {}) }))
  const out = path.resolve(__dirname, `../../crates/search/data/pages-${game}.json`)
  fs.writeFileSync(out, '[\n' + pages.map(p => JSON.stringify(p)).join(',\n') + '\n]\n')
  expect(pages.length).toBeGreaterThan(10)
})
