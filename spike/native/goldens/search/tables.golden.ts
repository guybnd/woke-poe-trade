// What today's answers know that isn't in the game's files, for
// crates/search/data/answers-<game>.json: one line a table.
import fs from 'fs'
import path from 'path'

it('writes the tables of PoE 1', async () => {
  vi.resetModules()
  const Data = await import('@/assets/data')
  Data.useGameData('poe1')
  const { RECIPES } = await import('@/web/woke/search/lookups/recipe-list')
  const { MEMBERS, REWARDS } = await import('@/web/woke/mechanics/betrayal')
  const { POE1_QUALITY } = await import('@/web/woke/search/lookups/quality')
  const { NIGHTMARE_MAPS } = await import('@/web/woke/boss-runs/nightmare')
  const { BOSSES } = await import('@/web/woke/boss-runs/bosses')
  const { GEM_DROPS } = await import('@/web/woke/search/lookups/gem-drops')
  const { godKills } = await import('@/web/woke/search/lookups/pantheon')
  const { actName, zoneFacts } = await import('@/web/woke/search/lookups/zones')
  const route = await import('@/web/woke/campaign/route-data')
  const zones = zoneFacts(route.routeSources, route.routeData)
  const gods = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../../../renderer/public/data/pantheon-data.json'), 'utf8')).gods
  const boss = (f: string) => BOSSES.find(b => b.tier === 'uber' && b.entry.some(e => e.name === f))?.name
  write('poe1', {
    recipes: RECIPES,
    betrayal: MEMBERS.map(m => [m, REWARDS[m]]),
    quality: POE1_QUALITY,
    // A map, and the bosses its fragments lead to.
    nightmare: NIGHTMARE_MAPS.map(m => [m.name.replace(/ Map$/, ''), m.favoured.map(boss).filter(Boolean)]),
    // Where a gem the campaign never gives drops.
    gemDrops: GEM_DROPS,
    // Who the levelling route kills for a god, and where.
    godKills: Object.fromEntries(gods.map((g: any) => [g.id, godKills(g, zones).map(k => [k.boss, `${actName(k.zone.act)}, ${k.zone.name}`])]))
  })
})
function write (game: string, tables: Record<string, unknown>) {
  const out = path.resolve(__dirname, `../../crates/search/data/answers-${game}.json`)
  const rows = (v: unknown) => Array.isArray(v) ? `[\n  ${v.map(r => JSON.stringify(r)).join(',\n  ')}\n]` : JSON.stringify(v)
  fs.writeFileSync(out, '{\n' + Object.entries(tables).map(([k, v]) => `"${k}": ${rows(v)}`).join(',\n') + '\n}\n')
  expect(Object.keys(tables).length).toBeGreaterThan(0)
}
