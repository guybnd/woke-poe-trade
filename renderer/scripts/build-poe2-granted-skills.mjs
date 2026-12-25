// The skills PoE 2 items grant ("Grants Skill: Level (1-20) Fireball"), for
// every unique and base that has one. The wiki's mod lists, which uniques.json
// and base-drops.json are made from, leave those lines out, and the game's own
// files don't say which unique has which mod, so they are Path of Building's.
//
//   npm run poe2-granted-skills                fetch Path of Building's data
//   npm run poe2-granted-skills -- <folder>    read a copy of its src/Data
//
// Writes public/data/poe2/granted-skills.json:
//   uniques   by name, the lines of each version, in the order uniques.json has
//             them (the unique itself, then its `variants`); one list where all
//             of them grant the same.
//   bases     by name, its lines.
//   passives  by skill, the passive that grants it and its ascendancy, from
//             passive-tree.json.
//
// Run it after the wiki's data and before build-item-skills.mjs, which finds
// the text of the skills named here.
// @ts-check
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const POB = 'https://raw.githubusercontent.com/PathOfBuildingCommunity/PathOfBuilding-PoE2/dev/src/Data/'
const DATA = path.join(path.dirname(fileURLToPath(import.meta.url)), '../public/data/poe2')
const SLOTS = ['axe', 'bow', 'claw', 'crossbow', 'dagger', 'fishing', 'flail', 'mace', 'sceptre', 'spear', 'staff', 'quarterstaff', 'sword', 'wand', 'helmet', 'body', 'focus', 'gloves', 'boots',
  'buckler', 'targe', 'crestshield', 'towershield', 'quiver', 'traptool', 'amulet', 'ring', 'belt', 'jewel', 'flask', 'talisman', 'incursionlimb']
const GRANTS = 'Grants Skill: '
/** Versions of a unique that no longer drop: "Pre 1.0.0", "Fire (Pre 0.2.1 )". */
const OLD = /(?:^|\()Pre \d/

/**
 * One unique's block of text: its name, and the lines of each kind of it that
 * still drops. A line's "{version:2}" and "{variant:1,3}" say which have it.
 * @param {string} block
 * @returns {{ name: string, kinds: string[][] } | null}
 */
export function kindsOf (block) {
  const lines = block.split('\n').map(l => l.trim()).filter(Boolean)
  if (lines.length < 2) return null
  /** @param {string} key */
  const named = (key) => lines.flatMap(l => l.startsWith(`${key}: `) ? [l.slice(key.length + 2)] : [])
  const version = named('Version').length
  const variants = named('Variant').map((name, i) => ({ name, id: i + 1 })).filter(v => !OLD.test(v.name))
  /** @param {string} line @param {string} key @param {number} id */
  const has = (line, key, id) => {
    const ids = new RegExp(`^(?:\\{[^}]*\\})*\\{${key}:([\\d,]+)\\}`).exec(line)
    return !ids || ids[1].split(',').map(Number).includes(id)
  }
  const now = lines.slice(2).filter(l => has(l, 'version', version))
  const kinds = (variants.length ? variants : [{ id: 0 }]).map(v => now.filter(l => !variants.length || has(l, 'variant', v.id)).map(l => l.replace(/^(?:\{[^}]*\})+/, '')))
  return { name: lines[0], kinds }
}

/** @param {string} lua */
export const blocksIn = (lua) => [...lua.matchAll(/\[\[\r?\n?([\s\S]*?)\]\]/g)].map(m => m[1])

/** @param {string} lua */
export function basesIn (lua) {
  /** @type {Map<string, string[]>} */
  const out = new Map()
  for (const [, body] of lua.matchAll(/^itemBases\["[^"]*"\] = \{\r?\n([\s\S]*?)^\}/gm)) {
    const name = /^\tname = "((?:[^"\\]|\\.)*)"/m.exec(body)?.[1]
    const implicit = /^\timplicit = "((?:[^"\\]|\\.)*)"/m.exec(body)?.[1]
    const lines = (implicit ?? '').split('\\n').filter(l => l.startsWith(GRANTS))
    if (name && lines.length && !/^\thidden = true/m.test(body)) out.set(name, lines)
  }
  return out
}

/** The kind most like a set of mods: how many of its lines it has, whatever they roll. @param {string[][]} kinds @param {string[]} mods */
function nearest (kinds, mods) {
  /** @param {string} l */
  const plain = (l) => l.replace(/\(?[\d.]+(?:-[\d.]+)?\)?/g, '#')
  const own = new Set(mods.map(plain))
  const score = (/** @type {string[]} */ k) => k.filter(l => own.has(plain(l))).length
  return kinds.reduce((best, k) => score(k) > score(best) ? k : best)
}

/**
 * @param {Array<{ name: string, kinds: string[][] }>} found
 * @param {Record<string, any>} uniques uniques.json's
 */
export function granted (found, uniques) {
  /** @type {Record<string, string[][]>} */
  const out = {}
  for (const { name, kinds } of found) {
    const own = uniques[name]
    if (!own || !kinds.some(k => k.some(l => l.startsWith(GRANTS)))) continue
    const each = [own, ...own.variants ?? []].map(v => nearest(kinds, [...v.implicit ?? [], ...v.explicit ?? []]).filter(l => l.startsWith(GRANTS)))
    out[name] = each.every(l => l.join() === each[0].join()) ? [each[0]] : each
  }
  return out
}

/**
 * @param {{ classes: Array<{ ascendancies: Array<{ id: string, name: string | null }> }>, nodes: Array<{ name: string, asc?: string, skill?: string, choiceOf?: number }> }} tree
 * @returns {Record<string, string[]>}
 */
export function passivesOf (tree) {
  const names = new Map(tree.classes.flatMap(c => c.ascendancies).map(a => [a.id, a.name]))
  /** @type {Record<string, string[]>} */
  const out = {}
  // A choice's kinds grant the skill of the passive they belong to: that one names it.
  for (const n of [...tree.nodes].sort((a, b) => Number(a.choiceOf !== undefined) - Number(b.choiceOf !== undefined))) {
    if (!n.skill || out[n.skill]) continue
    const asc = names.get(n.asc ?? '')
    out[n.skill] = asc ? [n.name, asc] : [n.name]
  }
  return out
}

/** @param {string} file */
async function source (file) {
  const dir = process.argv[2]
  if (dir) return fs.readFileSync(path.join(dir, file), 'utf8')
  const res = await fetch(POB + file, { signal: AbortSignal.timeout(60_000) })
  if (!res.ok) throw new Error(`${file}: ${res.status}`)
  return await res.text()
}

async function main () {
  const { uniques } = JSON.parse(fs.readFileSync(path.join(DATA, 'uniques.json'), 'utf8'))
  const found = []
  for (const file of [...SLOTS, 'Special/New']) found.push(...blocksIn(await source(`Uniques/${file}.lua`)).map(kindsOf).filter(u => u !== null))
  /** @type {Map<string, string[]>} */
  const bases = new Map()
  for (const slot of SLOTS) for (const [name, lines] of basesIn(await source(`Bases/${slot}.lua`))) bases.set(name, lines)
  /** @param {Record<string, unknown>} o */
  const sorted = (o) => Object.fromEntries(Object.entries(o).sort(([a], [b]) => a < b ? -1 : 1))
  const out = { uniques: sorted(granted(found, uniques)), bases: sorted(Object.fromEntries(bases)), passives: sorted(passivesOf(JSON.parse(fs.readFileSync(path.join(DATA, 'passive-tree.json'), 'utf8')))) }
  if (Object.keys(out.uniques).length < 100 || bases.size < 50) throw new Error('too few skills read: has Path of Building changed its files?')
  fs.writeFileSync(path.join(DATA, 'granted-skills.json'), JSON.stringify(out))
  console.log(`granted-skills.json: ${Object.keys(out.uniques).length} uniques, ${bases.size} bases, ${Object.keys(out.passives).length} skills of passives`)
  const missing = found.filter(u => !uniques[u.name] && u.kinds.some(k => k.some(l => l.startsWith(GRANTS)))).map(u => u.name)
  if (missing.length) console.log(`Not in uniques.json: ${missing.join(', ')}`)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) await main()
