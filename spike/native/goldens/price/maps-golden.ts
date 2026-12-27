// The map strips against today's app: every map-like item's verdict, juice,
// numbers and rated mods, on a fresh profile and with every mod rated; PoE 2's
// waystones and tablets the same; and a Nightmare Map's five maps and vaults.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { parseClipboard } from '@/parser'
import { checkMap, isMapLike, isUnsure } from '@/web/woke/map-mods/check'
import { initMapModsWidget, activeProfile } from '@/web/woke/map-mods/widget'
import { modRatings, setModRatings, type ModRating } from '@/web/woke/map-mods/rules'
import { checkPoe2Item, poe2Headline } from '@/web/woke/map-mods/poe2/check'
import { familyKey } from '@/web/woke/map-mods/poe2/waystone-rules'
import { defaultPoe2State } from '@/web/woke/map-mods/poe2/state'
import { NIGHTMARE_MAPS, expectedFragments } from '@/web/woke/boss-runs/nightmare'
import { nightmareMapsFor, typicalPick, vaultForNightmare } from '@/web/woke/vaults/vaults'
import { fixture, fixtureFiles } from '../../../../renderer/test/helpers/game-data'

const DATA = path.join(__dirname, '../../../../renderer/public/data')
const json = (file: string) => JSON.parse(fs.readFileSync(path.join(DATA, file), 'utf-8'))
const ORDER: ModRating[] = ['deadly', 'good', 'warn', 'ok']
const save = (game: string, lines: unknown[]) => {
  fs.writeFileSync(path.join(__dirname, `maps-${game}.ndjson.gz`), gzipSync(lines.map(l => JSON.stringify(l)).join('\n') + '\n', { level: 9 }))
  console.log(`${game}: ${lines.length} lines`)
}

export function writePoe1 () {
  const lines: unknown[] = []
  for (const id of ['items', 'items-new-league'].flatMap(d => fixtureFiles(d, '.txt').map(f => `${d}/${f}`))) {
    const text = fixture(id)
    const res = parseClipboard(text)
    if (res.isErr() || !isMapLike(res.value)) continue
    const item = res.value
    const config: any = {}
    initMapModsWidget(config)
    const look = () => {
      const r = checkMap(item, config)
      return {
        verdict: r.verdict.verdict, unsure: isUnsure(r), mods: r.verdict.mods.map((m: any) => [m.matcher, m.text, m.rating]),
        juice: r.juice?.score ?? null, props: r.props.map(p => [p.label, p.value]), unknown: r.unknown
      }
    }
    const fresh = look()
    const mode = checkMap(item, config).mode
    const ratings = { ...modRatings(activeProfile(config), mode) }
    fresh.mods.forEach((m, i) => { ratings[m[0]] = ORDER[i % 4] })
    setModRatings(activeProfile(config), mode, ratings)
    lines.push({ id, text, mode, fresh, ratings: Object.entries(ratings), rated: look() })
  }
  // One chaos a letter of its name: enough to tell every reward apart.
  const vaults = json('league/vaults.json')
  const price = (name: string) => name.length
  lines.push({
    nightmare: NIGHTMARE_MAPS.map(m => [m.name.replace(/ Map$/, ''), [...expectedFragments(m, 2)], vaultForNightmare(vaults, m.id)?.name]),
    vaults: vaults.vaults.map((v: any) => [v.name, nightmareMapsFor(vaults, v), typicalPick(v, price)])
  })
  save('poe1', lines)
}

export function writePoe2 () {
  const data = json('poe2/waystone-mods.json')
  const lines: unknown[] = []
  for (const f of fixtureFiles('poe2', '.txt')) {
    const text = fixture(`poe2/${f}`)
    const r = checkPoe2Item(text, data, defaultPoe2State())
    if (!r) continue
    lines.push({
      id: f, text, verdict: r.verdict, headline: poe2Headline(r), uses: r.uses,
      numbers: r.numbers && [r.numbers.rarity, r.numbers.pack, r.numbers.waystones, r.numbers.revives],
      rated: r.mods.filter(m => m.mod && m.rating !== 'ok').map(m => [familyKey(m.mod!), m.rating])
    })
  }
  save('poe2', lines)
}
