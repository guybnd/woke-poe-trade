// PoE 2's bulk exchange groups (api/trade2/data/static) as the app reads them:
// renderer/public/data/poe2/exchange-groups.json. Each group's id is the type
// poe.ninja files that category under (Forgemarks, Abyss, UncutGems...), so a
// group the trade site adds is a poe.ninja category the app downloads
// (background/poe2/ninja.ts), and its names are the Market's list of every item
// in it, priced or not (market/poe2/catalogue.ts). Written by
// poe2-trade-sync.mjs apply/snapshot.
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const ROOT = path.join(path.dirname(fileURLToPath(import.meta.url)), '..')
export const GROUPS_FILE = path.join(ROOT, 'renderer/public/data/poe2/exchange-groups.json')

/**
 * The groups with a label, in the site's order, each with its entries' names.
 * A group the site lists empty (Lineage Support Gems on 1.0's launch day)
 * keeps the names it had (`saved`: [group, id, text] rows, poe2-trade2/static.json).
 * @param {Array<{ id: string, label: string | null, entries: Array<{ id?: string, text?: string }> }>} live
 * @param {Array<[string, string, string]>} saved
 */
export function exchangeGroups (live, saved = []) {
  return live.filter(g => g.id && g.label).map(g => {
    let names = (g.entries ?? []).filter(e => e.id && e.id !== 'sep' && e.text).map(e => e.text)
    if (!names.length) names = saved.filter(r => r[0] === g.id).map(r => r[2])
    return { id: g.id, label: g.label, names: [...new Set(names)] }
  })
}

/** One group per line, so a diff shows what the site changed. */
export function groupsJson (groups, made = new Date().toISOString().slice(0, 10)) {
  return `{"source":"pathofexile.com/api/trade2/data/static","made":"${made}","groups":[\n${groups.map(g => JSON.stringify(g)).join(',\n')}\n]}\n`
}

export function writeGroups (live, saved) {
  fs.writeFileSync(GROUPS_FILE, groupsJson(exchangeGroups(live, saved)))
}
