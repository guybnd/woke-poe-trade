// Native's own settings file from an older version, a damaged one, one of a newer version, and the other
// game opened right after the start. Every file is made up: those of the first releases are from
// goldens/upgrade, made by their own code. How to write one: ../WRITING-PARTS.md.
import fs from 'node:fs'
import path from 'node:path'
import zlib from 'node:zlib'
import { NotReached } from '../runner.mjs'
import { part, start } from '../player.mjs'
import { GAME, enter, leave } from './desktop.mjs'
import { check, config, names, rows, said, show, shut, tickAlways, widget, without } from './settings-page.mjs'

const WIDGETS = ['menu', 'settings', 'price-check', 'item-check', 'woke-regex-library', 'woke-map-check'], KEY = 'Ctrl+Alt+D'
/** The tool that only this game has. */
const OWN = { 1: 'woke-essence-scan', 2: 'woke-runeshape-scan' }
/** Of the first release that had each game. */
const RELEASE = { 1: 'v0.1.0', 2: 'v1.330.25' }

/** The file of a player who had set that release up, with things of their own in it. */
function older (ctx, game) {
  const all = zlib.gunzipSync(fs.readFileSync(path.join(ctx.native, 'goldens/upgrade/releases.ndjson.gz'))).toString().trim().split('\n').map(l => JSON.parse(l))
  const c = all.find(r => r.release === RELEASE[game] && r.game === `poe${game}` && r.kind === 'set up').config
  Object.assign(c, { accountName: 'Made#1', fontSize: 19, ofLater: { kept: [1, null] } })
  c.woke.hints = without
  widget(c, 'woke-regex-library').entries.push({ id: 700, name: 'Made up', text: 'x|y', hotkey: null })
  if (c.woke.version === 5 || widget(c, 'woke-craft') || WIDGETS.some(t => !widget(c, t))) throw new Error('that release is no older one')
  return c
}
/** What isn't the player's any more, or null. */
function lost (c, was) {
  if (!c) return 'no whole settings'
  const no = ['accountName', 'fontSize', 'ofLater'].filter(k => show(c[k]) !== show(was[k])).concat(WIDGETS.filter(t => widget(c, t)?.wmId !== widget(was, t).wmId))
  if (!widget(c, 'woke-regex-library')?.entries.some(e => e.id === 700 && e.name === 'Made up' && e.text === 'x|y')) no.push('the regex')
  return no.length ? no.join(', ') : null
}
const upToDate = c => c?.woke?.version === 5 && !!widget(c, 'woke-craft') && !c.woke.off.includes('stacked-decks') && !!widget(c, 'woke-stacked-decks')
const at = (kept, name) => path.join(kept, 'apt-data', name)
const text = file => { try { return fs.readFileSync(file, 'utf8') } catch { return null } }
const like = (kept, begin) => fs.readdirSync(path.join(kept, 'apt-data')).filter(f => f.startsWith(begin))
const copies = kept => like(kept, 'config.before-upgrade-')
const copied = (finds, when, kept, was) => finds.check(`${when}: one copy of the file from before, to the letter`, copies(kept).length === 1 && text(at(kept, copies(kept)[0])) === was, show(copies(kept)))
const ticks = c => Object.values(widget(c, 'price-check')?.wokeTickPrefs ?? {})
/** Never on a mod: a change that needs no page. False when it isn't in `file`. */
async function change (p, ctx, s, file = 'config.json') {
  if (await check(p, ctx, 'ring', KEY) !== 'window') throw new NotReached(`no price check with ${KEY}, the key in the old file: ${names(p)}`)
  const r = rows(p).find(r => r.on)
  if (!r) throw new NotReached(`no ticked mod: ${said(rows(p))}`)
  await tickAlways(p, r, 'Never')
  const now = () => { try { return JSON.parse(text(at(s.kept, file))) } catch { return null } }
  const ok = await p.wait(() => ticks(now()).includes('off'), 6000, 150)
  await shut(p)
  return !!ok
}
/** What the open overlay says of the settings. */
async function notice (p, name) {
  await p.overlay(true)
  const up = await p.at('overlay', 'notice-config', 6000), word = up && p.places('overlay', 'words').map(w => w[0]).find(w => /^(Your settings|These settings)/.test(w))
  await p.keep(name)
  await p.overlay(false)
  return word ?? null
}
async function noNotice (p) {
  await p.overlay(true)
  const none = !!await p.at('overlay', 'all-tools', 5000) && !await p.at('overlay', 'notice-config', 1500)
  await p.overlay(false)
  return none
}
/** Other settings files in place of the ones there: `files` by name. */
const files = (kept, files) => {
  fs.mkdirSync(path.join(kept, 'apt-data'), { recursive: true })
  for (const f of like(kept, 'config.')) fs.rmSync(at(kept, f), { recursive: true, force: true })
  for (const [name, t] of Object.entries(files)) fs.writeFileSync(at(kept, name), t)
}
const begun = new Map()
const area = (name, parts, prefs, first) => ({
  name: `old-settings-${name}`, page: true, start: 60000, parts,
  open: start(ctx => ({ run: 'desktop', saved: true, page: false, prefs, before: kept => { const f = first(ctx); begun.set(kept, f); files(kept, f) } }))
})

const first = part('old-settings/older-version', 130, "With a settings file of an early release everything of the player's is there, the tools that are new since come in, and the file from before is kept beside it, once. The next start changes nothing.", 'That every tool shows what it had: only the settings file is looked at.', async (p, finds, ctx, s) => {
  const was = begun.get(s.kept)['config.json'], old = JSON.parse(was)
  finds.check('the old file is still there after the start, as it is or as a copy', [text(at(s.kept, 'config.json')), ...copies(s.kept).map(f => text(at(s.kept, f)))].includes(was), show(like(s.kept, 'config.')))
  finds.check('nothing is wrong, so nothing is said', await noNotice(p), names(p))
  if (!finds.check('a change is saved, made with the hotkey of the old file', await change(p, ctx, s))) return
  const now = config(s)
  finds.check("everything of the player's is there", !lost(now, old), lost(now, old))
  finds.check('and it is up to date, with the new tools, Stacked decks on', upToDate(now), show(now?.woke))
  finds.check(`with the tool of PoE ${ctx.game}`, widget(now, OWN[ctx.game]), now?.widgets.map(w => w.wmType).join(', '))
  copied(finds, 'after the change', s.kept, was)
  await p.keep('after')
  const q = await ctx.again(), then = config(s)
  finds.check('the next start has the change and the rest', ticks(then).includes('off') && !lost(then, old) && upToDate(then), lost(then, old) ?? show(then?.woke))
  finds.check('it adds no tool twice', show(then?.widgets.map(w => w.wmType).sort()) === show(now.widgets.map(w => w.wmType).sort()), then?.widgets.map(w => w.wmType).join(', '))
  copied(finds, 'after the next start', s.kept, was)
  finds.check('and it says nothing', await noNotice(q), names(q))
}, { covers: [] })

const RESET = 'Your settings file was damaged and there was no backup, so settings were reset. The old file is in the config folder.'
const RESTORED = 'Your settings file was damaged, so settings came back from a backup. Recent changes may be missing.'
const NEWER = "These settings come from a newer version, so changes won't be kept. Update the app to use them."
const UNSURE = "Your settings couldn't be upgraded, so defaults are on for now and changes won't be kept. Your file is untouched."
const second = part('old-settings/damaged-or-newer', 220, "A damaged file is told, kept, and the older copy beside it is used and brought up to date. One of a newer version, or one it can't be sure of, is told and stays to the letter: changes go beside it.", "The words in the notice come from the app's own places; the pictures show them.", async (p, finds, ctx, s) => {
  const { 'config.json': half, 'config.backup.json': backup } = begun.get(s.kept), old = JSON.parse(backup)
  const broken = (when, kept = s.kept) => finds.check(`${when}: the damaged file is kept, to the letter`, like(kept, 'config.broken-').some(f => text(at(kept, f)) === half), show(like(kept, 'config.')))
  let word = await notice(p, 'restored')
  finds.check('damaged, with an older copy beside it: it says so', word === RESTORED, word)
  broken('with a copy')
  if (finds.check('a change is saved', await change(p, ctx, s))) {
    const now = config(s)
    finds.check("the player's settings are back, and up to date", !lost(now, old) && upToDate(now), lost(now, old) ?? show(now?.woke))
    finds.check('that older copy is still there, to the letter', [...copies(s.kept), 'config.backup.json'].some(f => text(at(s.kept, f)) === backup), show(like(s.kept, 'config.')))
  }

  const newer = JSON.stringify({ ...old, configVersion: 19 }), unsure = JSON.stringify({ ...old, configVersion: 12 })
  let q = await ctx.again({ before: kept => files(kept, { 'config.json': newer }) })
  word = await notice(q, 'newer')
  finds.check('of a newer version: it says so', word === NEWER, word)
  if (finds.check('a change is saved beside it', await change(q, ctx, s, 'config.json.tmp'))) {
    const beside = JSON.parse(text(at(s.kept, 'config.json.tmp')))
    finds.check("with everything of the player's, still of that version", !lost(beside, old) && beside.configVersion === 19, lost(beside, old) ?? beside.configVersion)
  }
  finds.check('and the newer file is as it was, to the letter', text(at(s.kept, 'config.json')) === newer)

  let left = null
  q = await ctx.again({ before: kept => { left = text(at(kept, 'config.json')); files(kept, { 'config.json': unsure }) } })
  finds.check('also after the app ended', left === newer)
  word = await notice(q, 'unsure')
  finds.check("one it can't be sure of: it says so", word === UNSURE, word)
  q = await ctx.again({ before: kept => { left = text(at(kept, 'config.json')); files(kept, { 'config.json': half }) } })
  finds.check('and that file is as it was after the app ended, to the letter', left === unsure)
  word = await notice(q, 'reset')
  finds.check('damaged with no copy: it says that the settings were reset', word === RESET, word)
  broken('with none')
}, { covers: [] })

const third = part('old-settings/other-game-at-once', 120, "The game shuts right after a start with an old file and the other one opens: that game's own tool is in the settings too, once, and nothing of the player's is lost.", 'A change of games in the very moment the file is read: that is a test of the crate.', async (p, finds, ctx, s) => {
  const was = begun.get(s.kept)['config.json'], old = JSON.parse(was), to = 3 - ctx.game, tools = t => config(s)?.widgets.filter(w => w.wmType === t).length
  if (widget(old, OWN[1]) || widget(old, OWN[2])) throw new Error('the old file has these tools already')
  await leave(p)
  if (!finds.check(`the app finds PoE ${to}`, await enter(p, GAME[to]))) return
  finds.check(`the tool of PoE ${to} is there, once`, await p.wait(() => tools(OWN[to]) === 1, 6000, 150), String(tools(OWN[to])))
  finds.check(`and that of PoE ${ctx.game}`, tools(OWN[ctx.game]) === 1, String(tools(OWN[ctx.game])))
  finds.check("everything of the player's is there, and up to date", !lost(config(s), old) && upToDate(config(s)), lost(config(s), old) ?? show(config(s)?.woke))
  copied(finds, 'after it', s.kept, was)
  const all = config(s)?.widgets.map(w => w.wmType).sort()
  await leave(p)
  if (!finds.check(`the app finds PoE ${ctx.game} again`, await enter(p, GAME[ctx.game]))) return
  finds.check('back in the first game a change is saved', await change(p, ctx, s))
  finds.check('no tool came twice or went', show(config(s)?.widgets.map(w => w.wmType).sort()) === show(all), config(s)?.widgets.map(w => w.wmType).join(', '))
  copied(finds, 'at the end', s.kept, was)
}, { covers: [] })

const json = c => JSON.stringify(c, null, 2)
export default [
  area('older', [first], {}, ctx => ({ 'config.json': json(older(ctx, ctx.game)) })),
  area('damaged', [second], {}, ctx => { const t = json(older(ctx, ctx.game)); return { 'config.json': t.slice(0, t.length >> 1), 'config.backup.json': t } }),
  // The first release's, which has neither game's tool.
  area('game', [third], { game: 'auto' }, ctx => ({ 'config.json': json(older(ctx, 1)) }))
]
