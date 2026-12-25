// What today's Craft makes of real items of both games: each item as it's read, then a
// script of some 40 presses and edits on it. A line holds the script and, for every step, a
// sum of all Craft says (the item, its lists, every currency's outcome, its numbers). The
// texts themselves are too much to keep: WOKE_CRAFT_FULL=<folder> writes them there, and
// the Rust test then shows where the two differ.
import fs from 'fs'
import path from 'path'
import { gunzipSync, gzipSync } from 'zlib'
import * as Data from '@/assets/data'
import { ITEMS_ITERATOR, type BaseType } from '@/assets/data'
import { parseClipboard } from '@/parser'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { actionsFor, essenceActionFor, omensFor, omensOf, type CraftAction, type CraftOmen } from '@/web/woke/craft/actions'
import { anointLines, anointRefusal } from '@/web/woke/craft/anoint'
import { textParts } from '@/web/woke/craft/colour'
import { craftsCopy, typicalRoll, uniqueText } from '@/web/woke/craft/copy-text'
import { heldCorrupting, uniqueBlocks } from '@/web/woke/craft/corrupting'
import { divineOutcome, rollPlace, rollRows } from '@/web/woke/craft/divine'
import { addStep, baseStep, emptySocketsStep, levelStep, modStep, qualityStep, rarityStep, removeStep, resetStep, rollStep, runeStep, socketStep, uncorrupted, uncorruptStep, unsocketStep, whiteStep, type ModEdit } from '@/web/woke/craft/edits'
import { essenceOutcome, linesOf, outcomeOf, type Outcome } from '@/web/woke/craft/engine'
import { focusOf, litBy } from '@/web/woke/craft/focus'
import { implicitsFor, type ImplicitFile } from '@/web/woke/craft/implicits'
import { gameClassOf, poe1KindOf, type ItemMod } from '@/web/woke/craft/item'
import { bareNumbers, numbersOf, statLines, totalsOf } from '@/web/woke/craft/numbers'
import { emotionHold, emotionRows, emotionSides, type EmotionFile, type EmotionRow } from '@/web/woke/craft/poe2/emotions'
import { poe2KindOf } from '@/web/woke/craft/poe2/kind'
import { runesFor, type Rune } from '@/web/woke/craft/poe2/runes'
import type { CraftGame, CraftMod, CraftModFile, EssenceMod, Gen, ModPool } from '@/web/woke/craft/pool'
import { gradeMark, gradesFor, railFor, shortName, toggledOmens } from '@/web/woke/craft/rail'
import { readCopy, type BaseCtx } from '@/web/woke/craft/read'
import { rollsOf, stepRoll } from '@/web/woke/craft/rolls'
import { clashesOf, lockMark, lockText, sideChanceOf } from '@/web/woke/craft/row-marks'
import { boneRows, essenceGrid, essenceRowOpen, essencesForRow, listLayout, modRows, poolRows, tierLabel, type ModRow } from '@/web/woke/craft/rows'
import { craftOnly } from '@/web/woke/craft/rune-craft-only'
import { baseCopy, craftBases, craftTypes, poe1StatsOf, poe2StatsOf, type CraftBase, type StatsOf } from '@/web/woke/craft/setup'
import { corruptShape, drawReveal, press, pressEssence, reforge, reveal, wellChoices, type ForgeData, type SimItem, type Step } from '@/web/woke/craft/sim'
import type { SpecialData } from '@/web/woke/craft/special'

const DATA = path.resolve(__dirname, '../../../../renderer/public/data')
const FULL = process.env.WOKE_CRAFT_FULL
const json = <T>(f: string) => JSON.parse(fs.readFileSync(path.join(DATA, f), 'utf-8')) as T

function random (seed: number) {
  return () => {
    seed = (seed + 0x6D2B79F5) | 0
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}
/** FNV-1a, twice. */
function sum (text: string): string {
  let a = 0x811c9dc5
  let b = 0x01234567
  for (const c of Buffer.from(text, 'utf-8')) { a = Math.imul(a ^ c, 0x01000193); b = Math.imul(b ^ c, 0x01000193) }
  return (a >>> 0).toString(16) + '.' + (b >>> 0).toString(16)
}

const G = (g: Gen) => g === 'prefix' ? 0 : 1
const both: Gen[] = ['prefix', 'suffix']

class Dump {
  at = new Map<CraftMod, number>()
  constructor (readonly pool: ModPool) { [...pool.mods, ...pool.desecrated, ...pool.unlocked].forEach((m, i) => this.at.set(m, i)) }
  data (m: CraftMod | undefined) { return m ? this.at.get(m) ?? [m.text, m.level] : null }
  mod (m: ItemMod) {
    return [G(m.gen), m.name, m.tier ?? null, m.lines, m.tags, [m.fractured, m.crafted, m.desecrated, m.unrevealed, !!m.unique].map(Number).join(''), this.data(m.mod),
      m.veil ? [m.veil.lord ?? null, m.veil.minLevel ?? null] : null, m.mark ? [m.mark.kind, m.mark.grade ?? null, m.mark.minLevel ?? null, m.mark.vial ?? null] : null]
  }
  item (i: SimItem): unknown {
    const x = i.extraSlots
    return [i.name, i.base, i.itemClass, i.kind, i.rarity, i.itemLevel, i.quality, [i.corrupted, i.mirrored, i.fractured].map(Number).join(''), i.mods.map(m => this.mod(m)),
      x && (x.prefix || x.suffix) ? [x.prefix ?? 0, x.suffix ?? 0] : null, i.cannotRoll ?? [], i.runes, i.runeLines, i.sockets, i.runeSockets ?? null, i.implicits ?? null,
      i.enchant ?? null, i.enchant2 ?? null, i.anoints ?? [], i.destroyed ? i.destroyed === true ? 'destroyed' : 'replaced' : null, i.before ? this.item(i.before) : null]
  }
  outcome (i: SimItem, o: Outcome) {
    if (!o.ok) return o.why
    return [o.destructive, o.rarity, o.mode, both.map(g => o.adds[g].map(l => [l.family, l.text, l.best, l.worst, l.chance, l.tiers.map(t => [this.data(t.mod), t.chance])])),
      o.removes.map(r => [i.mods.indexOf(r.mod), r.chance]), o.forced?.essence ?? null, o.unknown, o.notes, o.says]
  }
  row (i: SimItem, r: ModRow) {
    return [r.key, r.state, r.text, r.badge, r.why, r.chance, r.tiers.map(t => [this.data(t.mod), t.chance, [t.tooHigh, t.onItem, t.belowGrade].map(Number).join('')]), r.lord ?? null, r.mod ? this.data(r.mod) : null,
      r.family ?? '', r.weight ?? 0, r.range ?? '', r.onMod ? i.mods.indexOf(r.onMod) : null, !!r.unknown, r.lock ?? null, r.needLevel ?? null, r.open ?? null, lockText(r, false), lockMark(r, false), lockText(r, true), lockMark(r, true), tierLabel(r)]
  }
  list (i: SimItem, rows: ModRow[]) {
    const l = listLayout(rows)
    const c = clashesOf(rows)
    return [rows.map(r => this.row(i, r)), [l.caret, l.tier, l.odds], rows.map(r => (c[r.key] ?? []).map(k => rows.findIndex(x => x.key === k))), sideChanceOf(rows)]
  }
}

interface World {
  game: CraftGame
  file: CraftModFile
  stats: StatsOf
  bases: CraftBase[]
  implicits?: ImplicitFile
  corruption?: { enchants: Array<{ text: string, on: Record<string, string | null> }> }
  special: SpecialData | null
  forge: ForgeData | null
  emotions?: EmotionFile
}
const quiet = <T>(f: () => T): T => { const log = console.log; console.log = () => {}; try { return f() } finally { console.log = log } }
function read (w: World, text: string) {
  const r = quiet(() => parseClipboard(text))
  return r.isOk() ? readCopy(w.game, text, r.value, w.file, w.game === 'poe2' ? poe2KindOf : poe1KindOf) : null
}

interface Now { item: SimItem, ctx: BaseCtx, runes: Rune[], emotions: EmotionRow[], enchants: string[], d: Dump }
function around (w: World, item: SimItem, ctx: BaseCtx): Now {
  const cls = gameClassOf(ctx.itemClass)
  return {
    item,
    ctx,
    d: new Dump(ctx.pool),
    runes: w.game === 'poe2' ? runesFor(ctx.itemClass) : [],
    emotions: w.emotions ? emotionRows(w.emotions, item.kind, ctx.pool) : [],
    enchants: w.corruption?.enchants.filter(e => cls in e.on).map(e => e.text) ?? []
  }
}
const corrupting = (w: World, n: Now) => ({ game: w.game, enchants: n.enchants, special: w.special, shape: corruptShape(n.item.itemClass, n.item.rarity, n.runes.length > 0, n.item.name, w.special), implicits: w.implicits ? implicitsFor(w.implicits, n.item.itemClass, n.item.itemLevel) : [] })

/** Everything the window could show of the item now, holding `held`. */
function look (w: World, n: Now, held: { action: CraftAction, omens: CraftOmen[], essence: EssenceMod | null } | null, all: boolean) {
  const { item: i, ctx, d } = n
  const { pool } = ctx
  const o = held && (held.essence ? essenceOutcome(i, pool, held.essence, held.action, held.omens) : outcomeOf(i, pool, held.action, held.omens))
  const lists = both.map(g => modRows(i, pool, g, o, held?.action ?? null))
  const lines = statLines(i, n.runes)
  const lit = litBy(held?.action ?? null, held?.essence ?? null, o)
  const out: unknown[] = [
    lists.map(l => d.list(i, l)),
    both.map(g => boneRows(i, pool, g).map(r => d.row(i, r))),
    both.map(g => poolRows(i, pool, g).map(p => [p.pool, p.rows.map(r => d.row(i, r))])),
    o && d.outcome(i, o),
    o && [lit.sort(), focusOf(o, lit, g => g === 'prefix' || !held!.omens.length)?.sort() ?? null],
    railFor(i, actionsFor(w.game)).map(a => a.id),
    [lines, numbersOf(i, ctx, lines), totalsOf(i, ctx, n.runes), rollRows(i).map(r => [r.key, r.text, r.tier ?? null, !!r.unique, r.values.map(v => [v.now, v.lo, v.hi, rollPlace(v)])])],
    [i.rarity === 'unique' ? uniqueBlocks(i, corrupting(w, n)).map(b => [b.currency, b.badge, b.note, b.outcomes.map(x => [x.id, x.label, x.list ?? [], x.chances ?? []])]) : null, (h => [h.outcomes.map(x => [x.id, x.label, x.list ?? [], x.chances ?? []]), h.badge, h.each, h.why, h.what])(heldCorrupting(held?.action.op, i, corrupting(w, n)))]
  ]
  if (all) {
    out.push(
      railFor(i, actionsFor(w.game)).flatMap(a => gradesFor(a, actionsFor(w.game))).map(a => [a.id, d.outcome(i, outcomeOf(i, pool, a))]),
      pool.essences.map(e => d.outcome(i, essenceOutcome(i, pool, e, essenceActionFor(e, w.game)))),
      lists.flat().filter(r => r.key.includes('|essence|')).map(r => [essencesForRow(r.key, pool).map(e => e.essence), essenceRowOpen(i, pool, r.key)]),
      divineOutcome(i, x => totalsOf(x, ctx, n.runes), random(5), 60),
      i.mods.flatMap(m => m.lines.map(l => [textParts(l).map(p => [p.text, p.tone ?? null]), rollsOf(l).map(r => [r.now, r.lo, r.hi, r.step, stepRoll(r, true), stepRoll(r, false)])])),
      anointRefusal(i)
    )
  }
  return out
}

type Op = [string, ...Array<string | number | boolean | null | string[]>]
/** One press or edit; null when the item doesn't take it. */
function apply (w: World, n: Now, op: Op, white: (base: string) => Now | null): { step: Step, now: Now } | null {
  const [what, ...x] = op
  const { item: i, ctx } = n
  const { pool } = ctx
  const rnd = random(x[0] as number)
  const own = (): string[] | undefined => ctx.copy.includes('{ Corruption Implicit') ? w.bases.find(b => b.name === i.base)?.implicits : undefined
  const done = (step: Step | null | undefined, now = n) => step ? { step, now: { ...now, item: step.item } } : null
  const pressed = (r: { item: SimItem, note: string, odds: string } | null, label: string) => done(r && { ...r, label })
  const all = [...pool.mods, ...pool.desecrated, ...pool.unlocked]
  switch (what) {
    case 'press': {
      const a = actionsFor(w.game).find(a => a.id === x[1])!
      const c = corrupting(w, n)
      const base = i.rarity === 'unique' ? white(i.base) : null
      return pressed(press(i, pool, a, omensFor(w.game).filter(o => (x[2] as string[]).includes(o.name)), rnd, { game: w.game, corruptions: c.enchants, implicits: c.implicits, shape: c.shape, special: c.special, target: i.mods[x[3] as number], white: base && { item: base.item, pool: base.ctx.pool } }), a.name)
    }
    case 'essence': { const e = pool.essences[x[1] as number]; return pressed(pressEssence(i, pool, e, essenceActionFor(e, w.game), omensFor(w.game).filter(o => (x[2] as string[]).includes(o.name)), rnd), e.essence) }
    case 'emotion': { const e = emotionHold(n.emotions[x[1] as number], x[2] as Gen | null); return e ? pressed(pressEssence(i, pool, e, essenceActionFor(e, w.game), [], rnd), e.essence) : null }
    case 'reforge': return pressed(reforge(i, pool, w.forge, rnd), 'Reforge')
    case 'reveal': {
      const v = i.mods.find(m => m.unrevealed)
      const three = v ? drawReveal(wellChoices(i, pool, v), rnd) : []
      return v && three.length ? pressed({ item: reveal(i, v, three[three.length - 1], rnd), note: three.map(m => m.text).join('|'), odds: '' }, 'Reveal') : null
    }
    case 'mod': return i.mods[x[1] as number] && !i.mods[x[1] as number].unrevealed ? done(modStep(i, i.mods[x[1] as number], x[2] as ModEdit, rnd, all[x[3] as number])) : null
    case 'remove': return i.mods[x[1] as number] ? done(removeStep(i, i.mods[x[1] as number])) : null
    case 'add': return done(addStep(i, all[x[1] as number], rnd, x[2] === 'fractured' ? { fractured: true } : x[2] === 'desecrated' ? { desecrated: true } : {}))
    case 'rarity': return done(rarityStep(i, x[1] as 'magic'))
    case 'white': return done(whiteStep(i, x[1] as boolean))
    case 'level': return done(levelStep(i, i.itemLevel, x[1] as number, pool))
    case 'quality': return done(qualityStep(i, i.quality, x[1] as number))
    case 'uncorrupt': return i.corrupted ? done(uncorruptStep(i, own())) : null
    case 'reset': { const base = white(i.base); const c = i.rarity === 'unique' ? base?.item : uncorrupted(i, own()); return c ? done(resetStep(i, c, x[1] as 'magic'), i.rarity === 'unique' ? base! : n) : null }
    case 'socket': return done(socketStep(i, x[1] as 1))
    case 'rune': return n.runes.length ? done(runeStep(i, n.runes[x[1] as number])) : null
    case 'unsocket': return i.runes.length ? done(unsocketStep(i, i.runes.length - 1, n.runes.find(r => r.name === i.runes[i.runes.length - 1]))) : null
    case 'empty': return i.runeLines.length ? done(emptySocketsStep(i)) : null
    case 'roll': { const m = i.mods[x[1] as number]; const line = m?.lines[x[2] as number]; return line ? done(rollStep(i, m, x[2] as number, x[3] as number, x[4] as number, null)) : null }
    case 'base': {
      const to = white(x[1] as string)
      return to ? done(baseStep(i, to.item, to.ctx.pool, w.bases.find(b => b.name === x[1] && ctx.copy.includes('{ Corruption Implicit'))?.implicits), to) : null
    }
  }
  throw new Error(what)
}

/** A press or edit the item could take. */
function pick (w: World, n: Now, r: () => number): Op {
  const upto = (k: number) => Math.floor(r() * k)
  const one = <T>(l: readonly T[]): T => l[upto(l.length)]
  const { item: i } = n
  const { pool } = n.ctx
  const seed = upto(1e9)
  const mod = upto(Math.max(1, i.mods.length))
  const k = r()
  if (i.mods.some(m => m.unrevealed) && r() < 0.5) return ['reveal', seed]
  if (i.mods.some(m => m.mark) && r() < 0.4) return ['reforge', seed]
  if (i.corrupted && r() < 0.35) return ['uncorrupt', seed]
  if (k < 0.55) {
    const rail = railFor(i, actionsFor(w.game)).filter(a => !['vaal', 'architect'].includes(a.id) || r() < 0.4)
    if (rail.length) {
      const a = one(gradesFor(one(rail), actionsFor(w.game)))
      let on: string[] = []
      const own = omensOf(a, omensFor(w.game))
      for (let k = upto(3); k-- && own.length;) on = toggledOmens(on, one(own).name, own)
      return ['press', seed, a.id, on, mod]
    }
  }
  if (k < 0.65 && pool.essences.length) return ['essence', seed, upto(pool.essences.length), w.game === 'poe2' && r() < 0.4 ? [one(omensFor(w.game).filter(o => o.on.includes('essence'))).name] : []]
  if (k < 0.72 && n.emotions.length) return ['emotion', seed, upto(n.emotions.length), one([null, 'prefix', 'suffix'])]
  const count = pool.mods.length + pool.desecrated.length + pool.unlocked.length
  switch (upto(15)) {
    case 0: case 1: return count ? ['add', seed, upto(count), one([null, null, 'fractured', 'desecrated'])] : ['white', seed, true]
    case 2: { const m = i.mods[mod]?.mod; const all = [...pool.mods, ...pool.desecrated, ...pool.unlocked]; const same = all.map((x, k) => [x, k] as const).filter(([x]) => x.family === m?.family); return same.length ? ['mod', seed, mod, 'tier', one(same)[1]] : ['mod', seed, mod, 'reroll', null] }
    case 3: return ['mod', seed, mod, one(['remove', 'fracture', 'reroll', 'max']), null]
    case 4: return ['remove', seed, mod]
    case 5: return i.rarity === 'unique' || i.corrupted ? ['reset', seed, one(['normal', 'magic', 'rare'])] : ['rarity', seed, one(['normal', 'magic', 'rare'])]
    case 6: return i.rarity === 'unique' ? ['quality', seed, 13] : ['white', seed, r() < 0.5]
    case 7: return ['level', seed, 1 + upto(100)]
    case 8: return ['quality', seed, upto(31)]
    case 9: return n.runes.length ? ['rune', seed, upto(n.runes.length)] : ['level', seed, 84]
    case 10: return n.runes.length ? one<Op>([['socket', seed, 1], ['unsocket', seed], ['empty', seed]]) : ['quality', seed, 20]
    case 11: case 12: { const l = i.mods[mod]?.lines ?? []; const line = upto(Math.max(1, l.length)); const v = rollsOf(l[line] ?? '')[0]; return ['roll', seed, mod, line, 0, v ? Math.round((v.lo + r() * (v.hi - v.lo) * 1.2) * 100) / 100 : 1] }
    case 13: { const same = w.bases.filter(b => b.itemClass === i.itemClass); return i.rarity === 'unique' || !same.length ? ['quality', seed, 7] : ['base', seed, one(same).name] }
    default: return i.rarity === 'unique' ? ['mod', seed, mod, 'max', null] : ['base', seed, one(w.bases).name]
  }
}

function walk (w: World, text: string, id: string, steps: number, full: string[]) {
  const r = read(w, text)
  if (!r) return null
  const say = (x: unknown) => { const t = JSON.stringify(x); full.push(t); return sum(t) }
  if (!r.item) return { text, none: r.itemClass }
  let seed = 7
  for (const c of id) seed = Math.imul(seed ^ c.charCodeAt(0), 0x01000193)
  const rnd = random(seed)
  const whites = new Map<string, Now | null>()
  const white = (name: string) => {
    if (!whites.has(name)) {
      const b = w.bases.find(b => b.name === name)
      const got = b ? read(w, baseCopy(b, 82)) : null
      whites.set(name, got?.item ? around(w, got.item, got.ctx) : null)
    }
    return whites.get(name)!
  }
  let now = around(w, r.item, r.ctx)
  const out: unknown[] = []
  const first = [now.d.item(now.item), r.ctx.weapon, r.ctx.defence, bareNumbers(r.ctx), look(w, now, null, true)]
  const start = say(first)
  for (let k = 0; k < steps; k++) {
    const op = pick(w, now, rnd)
    const got = apply(w, now, op, white)
    if (!got) { out.push([op, say(null)]); continue }
    now = got.now
    // Hold what the item takes now, with an omen or two: its lists by it.
    const rail = railFor(now.item, actionsFor(w.game)).flatMap(a => gradesFor(a, actionsFor(w.game)))
    let held: [string, string[]] | [number] | null = null
    if (rnd() < 0.7 && rail.length) {
      const a = rail[Math.floor(rnd() * rail.length)]
      const own = omensOf(a, omensFor(w.game))
      held = [a.id, own.length && rnd() < 0.5 ? [own[Math.floor(rnd() * own.length)].name] : []]
    } else if (rnd() < 0.5 && now.ctx.pool.essences.length) held = [Math.floor(rnd() * now.ctx.pool.essences.length)]
    const essence = held && typeof held[0] === 'number' ? now.ctx.pool.essences[held[0]] : null
    const h = held && { essence, action: essence ? essenceActionFor(essence, w.game) : actionsFor(w.game).find(a => a.id === held![0])!, omens: omensFor(w.game).filter(o => (held![1] as string[] | undefined)?.includes(o.name)) }
    const { step } = got
    out.push([op, held, say([step.label, step.note, step.odds, step.used ?? null, now.d.item(now.item), look(w, now, h, k % 8 === 0)])])
    // An item that's gone takes nothing more.
    if (now.item.destroyed) break
  }
  return { text, start, steps: out }
}

/** The lists that don't hang on an item. */
function lists (w: World, pools: Map<string, ModPool>) {
  const classes = [...new Set(w.bases.map(b => b.itemClass))]
  return {
    bases: w.bases.map(b => [b.name, b.category, b.itemClass, b.props, b.defences, b.stats, b.level, b.weapon ?? null, b.implicits, b.rank, baseCopy(b, 71)]),
    types: craftTypes(w.game, w.bases),
    actions: actionsFor(w.game).map(a => [a.id, a.name, a.text, gradeMark(a), shortName(a), a.group, omensOf(a, omensFor(w.game)).map(o => o.name), classes.filter(c => a.classes?.test(c))]),
    omens: omensFor(w.game).map(o => [o.name, o.text]),
    runes: w.game === 'poe2' ? classes.map(c => [c, runesFor(c).map(r => [r.name, r.group, r.lines, craftOnly(r), r.effect.extra ? [r.effect.extra.prefix ?? 0, r.effect.extra.suffix ?? 0] : null, r.effect.transform ? Object.entries(r.effect.transform).sort() : [], r.effect.unlocks ?? null])]) : [],
    pools: [...pools].map(([kind, p]) => {
      const grid = essenceGrid(p.essences)
      const name = (e: EssenceMod | null) => e?.essence ?? null
      const emotions = w.emotions ? emotionRows(w.emotions, kind, p) : []
      const lines = linesOf(p.mods, null)
      return [kind, p.mods.map(m => [m.name, G(m.gen), m.family, m.level, m.weight, !!m.guessed, m.tier, m.tiers, !!m.attack, !!m.caster]), both.map(g => lines[g].map(l => [l.family, l.text, l.best, l.worst])),
        p.essences.map(e => [e.essence, e.gen, e.family, e.level, e.text, !!e.alloy, e.sides ?? [e.gen], essenceActionFor(e, w.game).text]),
        [grid.heads.map(h => [h.numeral, h.name]), grid.rows.map(r => [r.type, r.side, r.cells.map(name)]), grid.single.map(name), grid.singleName, grid.alloys.map(name)],
        emotions.map(e => [e.name, e.grade, e.adds.map(a => [a.gen, a.family, a.text, a.emotion!.name, a.emotion!.fractured])]), emotionSides(emotions).map(s => [s.side, s.rows.map(r => [r.row.name, r.adds.map(a => a.text)])])]
    })
  }
}

function write (w: World, extra: string[]) {
  const raw = gunzipSync(fs.readFileSync(path.join(__dirname, `../parser-${w.game}.ndjson.gz`))).toString().split('\n').slice(1).filter(Boolean).map(l => JSON.parse(l) as { id: string, text: string })
  const gear = raw.filter(x => /^Rarity: (?:Normal|Magic|Rare|Unique)$/m.test(x.text) && !/^Item Class: Maps$/m.test(x.text))
  // Every item with its mods in full, and a share of the rest: they differ in their base alone.
  const rich = (t: string) => /^\{ .*(?:Prefix|Suffix|Unique|Implicit) Modifier/m.test(t)
  const items = gear.filter((x, n) => (rich(x.text) && !(w.game === 'poe1' && /^Rarity: Unique$/m.test(x.text))) || n % 12 === 0)
  // One base of every type and defence, white.
  const seen = new Set<string>()
  for (const b of w.bases) { const k = `${b.category}|${b.defences.join()}|${/Jewel/.test(b.category) ? b.name : ''}`; if (!seen.has(k)) { seen.add(k); items.push({ id: `base/${b.name}`, text: baseCopy(b, 60 + (b.name.length % 27)) }) } }
  extra.forEach((text, n) => items.push({ id: `extra/${n}`, text }))
  const full: string[] = []
  const pools = new Map<string, ModPool>()
  const lines: unknown[] = []
  for (const x of items) {
    const from = full.length
    const got = walk(w, x.text, x.id, 24, full)
    if (got) { lines.push({ id: x.id, ...got, at: from }) }
    const r = read(w, x.text)
    if (r?.item?.kind && !pools.has(r.item.kind)) pools.set(r.item.kind, r.ctx.pool)
  }
  const out = lists(w, pools)
  const heads = Object.entries(out).map(([k, v]) => { const t = JSON.stringify(v); full.push(t); return [k, sum(t), full.length - 1] })
  // Copies: which ones Craft takes, and their anoints.
  const copies = raw.map(x => [craftsCopy(x.text), anointLines(x.text)])
  fs.writeFileSync(path.join(__dirname, `craft-${w.game}.ndjson.gz`), gzipSync([{ heads, kinds: [...pools.keys()], copies: sum(JSON.stringify(copies)) }, ...lines].map(l => JSON.stringify(l)).join('\n') + '\n', { level: 9 }))
  if (FULL) { fs.mkdirSync(FULL, { recursive: true }); const to = fs.openSync(path.join(FULL, `craft-${w.game}.txt`), 'w'); for (const l of [...full, JSON.stringify(copies)]) fs.writeSync(to, l + '\n'); fs.closeSync(to) }
  console.log(`${w.game}: ${lines.length} items, ${pools.size} kinds, ${lines.filter(l => (l as { none?: string }).none != null).length} with no list`)
}

const bases = (w: World) => craftBases(w.game, ITEMS_ITERATOR('') as Iterable<BaseType>, w.file, w.stats)

it('PoE 1', async () => {
  await Data.init()
  const w: World = { game: 'poe1', file: json('craft-mods.json'), stats: poe1StatsOf(json('tips/bases.json'), json('tips/base-extras.json')), bases: [], implicits: json('corrupted-implicits.json'), special: null, forge: null }
  w.bases = bases(w)
  // Bench mods that lock a side or a type, and a Kinetic Wand.
  const rare = (base: string, cls: string, mods: string[], more = '') => `Item Class: ${cls}\nRarity: Rare\nDoom Thing\n${base}\n--------\nItem Level: 84\n--------\n${more}${mods.join('\n')}`
  const life = '{ Prefix Modifier "Hale" (Tier: 13) — Life }\n+5(3-9) to maximum Life'
  const fire = '{ Suffix Modifier "of the Whelpling" (Tier: 8) — Elemental, Fire, Resistance }\n+9(6-11)% to Fire Resistance'
  const bench = (side: string, line: string) => `{ Master Crafted ${side} Modifier "of Crafting" (Rank: 1) }\n${line}`
  write(w, [
    ...['Prefixes Cannot Be Changed', 'Suffixes Cannot Be Changed', 'Cannot roll Attack Modifiers', 'Cannot roll Caster Modifiers', '1 Prefix Modifier Cannot Be Changed'].flatMap(l => [rare('Two-Stone Ring', 'Rings', [life, fire, bench(l.startsWith('Suff') ? 'Prefix' : 'Suffix', l)]), rare('Imbued Wand', 'Wands', [fire, bench(l.startsWith('Suff') ? 'Prefix' : 'Suffix', l)])]),
    rare('Kinetic Wand', 'Wands', [fire], '{ Implicit Modifier — Caster }\nCannot roll Caster Modifiers\n--------\n'),
    uniqueText('Berek\'s Grip', 'Two-Stone Ring', 'Rings', ['+(12-16)% to Cold and Lightning Resistances'], ['(25-30)% increased Cold Damage', 'Adds 1 to (50-70) Lightning Damage to Spells and Attacks', '+(30-60) to maximum Life', '1% of Damage Leeched as Life against Shocked Enemies'].map(typicalRoll))
  ])
})
it('PoE 2', async () => {
  Data.useGameData('poe2')
  await Data.init()
  useGameReader(POE2_READER)
  const w: World = { game: 'poe2', file: json('poe2/mod-tiers.json'), stats: poe2StatsOf(json('poe2/base-drops.json')), bases: [], corruption: json('poe2/corruption.json'), special: json('poe2/corruption-special.json'), forge: json('poe2/forgemarks.json'), emotions: json('poe2/emotions.json') }
  w.bases = bases(w)
  // Vaal uniques and Headhunter, with corruptions of their own.
  const cult = Object.entries(w.special!.cultivation).slice(0, 6).map(([name, pool], k) => `Item Class: Gloves\nRarity: Unique\n${name}\nStocky Mitts\n--------\nItem Level: 80\n--------\n${pool.slice(0, 3).map(l => `{ Unique Modifier }\n${typicalRoll(l)}`).join('\n')}${k % 2 ? '\n--------\nCorrupted' : ''}`)
  write(w, [...cult, uniqueText('Headhunter', 'Heavy Belt', 'Belts', ['(20-30)% increased Stun Threshold'], ['+(40-60) to maximum Life', '+(20-40) to Strength'])])
})
