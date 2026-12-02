// Builds the crafting bench and Harvest craft table the Ctrl+Space search
// shows (public/data/craft-data.json, fetched when the palette opens, so it
// adds nothing to the JS bundle). Run it once a league:
//   npm run craft-data
// Sources: the game's own tables (scripts/game-data: CraftingBenchOptions,
// RecipeUnlockDisplay, HarvestCraftOptions, ...), and RePoE's mods and stat
// translations (MIT) for each crafted mod's wording and affix side. Until
// 2026-12 this read poedb's Crafting Bench and Horticrafting pages.
//
// Each run prints what changed against the previous file and stops if more
// than 20 crafts went missing (pass --accept to write anyway).
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { load as loadRepoe, modText, sources } from './build-mod-tiers.mjs'

const here = dirname(fileURLToPath(import.meta.url))
const OUT = join(here, '../public/data/craft-data.json')

// HarvestCraftOptions.LifeforceTypes: the game's lifeforce kinds by number.
const LIFEFORCE = { 1: 'Wild Crystallised Lifeforce', 2: 'Vivid Crystallised Lifeforce', 3: 'Primal Crystallised Lifeforce', 4: 'Sacred Crystallised Lifeforce', 5: 'Crystallised Rancour' }

// "<white>{Reforge} a Rare item ... <craftingfire>{Fire} modifier" -> plain text.
export const plainMarkup = (s) => s.replace(/<[^>]*>/g, '').replace(/[{}]/g, '').replace(/\s+/g, ' ').trim()

// The family a bench row folds under: its mod's lines with each value, sign
// included, as '#' ("# to maximum Life").
export const familyOf = (text) => text.split('\n').map(l => l.replace(/[+-]?\(-?[\d.]+[–-]-?[\d.]+\)|[+-]?\d+(\.\d+)?/g, '#')).join(' / ')

/**
 * @param game openGame('poe1') result
 * @param src RePoE sources() (mods, stat translations, gems)
 */
export async function buildCraftData (game, src) {
  const [bench, mods, bases, cats, recipes, areas, harvestRows] = await Promise.all([
    game.table('CraftingBenchOptions'),
    game.table('Mods', ['Id']),
    game.table('BaseItemTypes', ['Name']),
    game.table('CraftingItemClassCategories', ['Text']),
    game.table('RecipeUnlockDisplay'),
    game.table('WorldAreas', ['Name']),
    game.table('HarvestCraftOptions')
  ])
  const byRecipe = new Map(recipes.map(r => [r.RecipeId, r]))
  const rows = []
  for (const b of bench) {
    // Disabled options are gone from the game (the old map device crafts).
    if (b.IsDisabled) continue
    const modKey = b.AddMod ?? b.AddEnchantment
    const id = modKey != null ? mods[modKey].Id : null
    const m = id ? src.mods[id] : null
    // Ranges with an en dash, "+(15–25) to maximum Life", as the app reads them.
    const text = (m ? modText(src, m.stats ?? [], m.grants_effects, { lines: true }) : b.Name).replace(/\((-?[\d.]+)-(-?[\d.]+)\)/g, '($1–$2)')
    if (!text) continue
    const recipe = (b.RecipeIds ?? []).map(r => byRecipe.get(r)).find(Boolean)
    // "Labyrinth Trial in The Lower Prison", an area, or known from the start.
    const unlock = recipe ? (recipe.UnlockDescription || (recipe.UnlockArea != null ? areas[recipe.UnlockArea].Name : 'Default')) : 'Default'
    // Socket crafts and the like have no mod: their recipe's group ("Socket Links - Rank 2").
    const family = m ? familyOf(text) : (recipe ? recipe.Description.split(' - ')[0] : text)
    rows.push({
      f: family,
      t: text,
      c: b.Cost_BaseItemTypes.map((k, i) => [b.Cost_Values[i], bases[k].Name]),
      i: [...new Set(b.CraftingItemClassCategories.map(k => cats[k].Text))],
      u: unlock,
      ...(m?.generation_type === 'prefix' ? { s: 'p' } : m?.generation_type === 'suffix' ? { s: 's' } : {})
    })
  }
  // The same craft under several item lists (weapons / armour / jewellery): one row.
  const merged = new Map()
  for (const r of rows) {
    const key = `${r.t}|${JSON.stringify(r.c)}|${r.u}`
    const had = merged.get(key)
    if (had) had.i = [...new Set([...had.i, ...r.i])]
    else merged.set(key, r)
  }
  const harvest = harvestRows
    .filter(h => h.LifeforceTypes?.length && h.Text)
    .map(h => ({ t: plainMarkup(h.Text), c: h.LifeforceTypes.map((k, i) => [h.LifeforceCosts[i], LIFEFORCE[k] ?? `Lifeforce ${k}`]) }))
  return { bench: [...merged.values()], harvest }
}

// Compact: currency and item class names once, tiers under their mod family.
//   cur: currency names; cls: item class names
//   bench: [{ f: family, s?: 'p'|'s', r: [[text, [[qty, cur#]], [cls#], unlock]] }]
//   harvest: [[text, [[qty, cur#]]]]
export function pack ({ bench, harvest }) {
  const cur = []
  const cls = []
  const idx = (list, name) => { let i = list.indexOf(name); if (i < 0) { i = list.length; list.push(name) } return i }
  const cost = (c) => c.map(([q, name]) => [q, idx(cur, name)])
  const families = new Map()
  for (const r of bench) {
    const fam = families.get(r.f) ?? { f: r.f, r: [], sides: new Set() }
    if (r.s) fam.sides.add(r.s)
    fam.r.push([r.t, cost(r.c), r.i.map(n => idx(cls, n)), r.u])
    families.set(r.f, fam)
  }
  const bench_ = [...families.values()].map(({ f, r, sides }) => {
    const one = sides.size === 1 ? [...sides][0] : undefined
    return { f, ...(one ? { s: one } : {}), r }
  })
  return { cur, cls, bench: bench_, harvest: harvest.map(h => [h.t, cost(h.c)]) }
}

// The crafts of a packed file, as "text | cost" keys (dashes made plain).
export function craftKeys (data) {
  const cost = (c) => c.map(([q, k]) => `${q} ${data.cur[k]}`).join(', ')
  return {
    bench: new Set(data.bench.flatMap(f => f.r.map(r => `${r[0].replace(/–/g, '-')} | ${cost(r[1])}`))),
    harvest: new Set(data.harvest.map(h => `${h[0]} | ${cost(h[1])}`))
  }
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const args = process.argv.slice(2)
  const steam = args[args.indexOf('--steam') + 1]
  // Loaded here, not at the top: tests import this file without the extractor installed.
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const game = await openGame('poe1', args.includes('--steam') ? { steam } : {})
  const built = await buildCraftData(game, sources(await loadRepoe()))
  if (built.bench.length < 400 || built.harvest.length < 40) throw new Error(`too few rows: ${built.bench.length} bench, ${built.harvest.length} harvest`)
  const data = pack(built)
  if (existsSync(OUT)) {
    const before = craftKeys(JSON.parse(readFileSync(OUT, 'utf8')))
    const after = craftKeys(data)
    let lost = 0
    for (const part of ['bench', 'harvest']) {
      const gone = [...before[part]].filter(k => !after[part].has(k))
      const fresh = [...after[part]].filter(k => !before[part].has(k))
      lost += gone.length
      console.log(`${part}: ${gone.length} gone, ${fresh.length} new`)
      for (const g of gone.slice(0, 8)) console.log(`  - ${g.replace(/\n/g, ' / ')}`)
      for (const g of fresh.slice(0, 8)) console.log(`  + ${g.replace(/\n/g, ' / ')}`)
    }
    if (lost > 20 && !args.includes('--accept')) {
      console.error(`${lost} crafts would go missing: check the list above, or pass --accept`)
      process.exit(1)
    }
  }
  writeFileSync(OUT, JSON.stringify(data) + '\n')
  console.log(`patch ${game.version}: ${built.bench.length} bench rows in ${data.bench.length} families, ${built.harvest.length} Harvest crafts -> ${OUT}`)
}
