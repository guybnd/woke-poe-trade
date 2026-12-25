// The loot filter: its window, its item card and its keys. The files it saves go to
// the made-up user's game folder of this start, never to the player's: `home` asks the app before each first save.
import fs from 'node:fs'
import path from 'node:path'
import { middle, part, start } from '../player.mjs'
import { grown } from '../png.mjs'
import { NotReached } from '../runner.mjs'
import { sleep } from '../session.mjs'

export const EDITOR = 'Alt+Shift+F', CARD = 'Alt+F', STRICTER = 'Alt+]', LOOSER = 'Alt+[', RELOAD = 'Alt+L'
/** A player's filter tool, with its usual keys and one to load it again. */
export const withFilter = c => c.widgets.push({
  wmId: 90, wmType: 'woke-loot-filter', wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 10, y: 12 },
  sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F', reloadHotkey: 'Alt + L', stricterHotkey: 'Alt + BracketRight', looserHotkey: 'Alt + BracketLeft',
  reloadViaChat: true, reloadWhenSafe: true, folder: ''
})
/** Where the game of this start keeps its filters: the app finds it there by itself. */
export const gameFolder = (kept, game) => path.join(kept, 'user/Documents/My Games', game === 2 ? 'Path of Exile 2' : 'Path of Exile')

// ---- what it saved ----
export const LEVELS = ['Soft', 'Regular', 'Semi-strict', 'Strict', 'Very strict', 'Uber strict', 'Uber plus']
const NAME = 'Loot filter (woke)'
/** A player's own filter by the same name: no text of ours, and not even good UTF-8. */
export const MINE = Buffer.concat([Buffer.from('\ufeff# My own filter, not of woke\r\nShow\r\n\tClass "Rings"\r\n# \u00e4\u20ac '), Buffer.from([0xff, 0xfe, 0x00, 0x80]), Buffer.from('\r\nHide\n')])
const bytes = f => { try { return fs.readFileSync(f) } catch { return null } }
export const size = f => { const b = bytes(f); return b ? `${b.length} bytes` : 'no file' }
/** The text of a filter of ours with all of it there, from its first line to its last rule, or null. */
export function whole (file) {
  const t = bytes(file)?.toString('utf8') ?? ''
  if (!/^# WOKE-LOOT-FILTER-EDITOR\r?\n/.test(t) || (t.match(/^(Show|Hide)\b/gm)?.length ?? 0) < 1000) return null
  const last = t.slice(t.lastIndexOf('\nShow'))
  return last.includes('$type->woke->rest $tier->unknown') && /SetBackgroundColor 100 0 100 255\s*$/.test(last) ? t : null
}
/** The Strictness its second line names. */
export const strict = t => LEVELS.indexOf(/^# woke-poe-trade's own loot filter, ([^,.]+)/m.exec(t ?? '')?.[1])
/** How loud one of it is, at any stack and in any area: `s1` to `s5`, or `hidden`. */
export function stepOf (text, name) {
  for (const b of (text ?? '').split(/^(?=(?:Show|Hide)\b)/m)) {
    const m = /^(Show|Hide) # \$type->woke->currency \$tier->(\w+)/.exec(b)
    if (m && b.includes(`"${name}"`) && !/^\s*(StackSize|AreaLevel)\b/m.test(b)) return m[1] === 'Hide' ? 'hidden' : m[2]
  }
  return null
}
export const settings = (kept, game) => { try { return JSON.parse(fs.readFileSync(path.join(kept, 'loot', `poe${game}`, 'settings.json'), 'utf8')) } catch { return {} } }
/** What was kept of others' files before a save went over them. */
function copies (kept, game) {
  const dir = path.join(kept, 'filters-before', `poe${game}`)
  try { return fs.readdirSync(dir).filter(f => f !== 'index.json').map(f => fs.readFileSync(path.join(dir, f))) } catch { return [] }
}

// ---- the window ----
/** The file it saves to, once the app itself said that it's this start's own. */
export const home = async (p, { game }, s) => path.join(await p.filters(gameFolder(s.kept, game)), `${NAME}.filter`)
export async function open (p) {
  if (!p.place('overlay', 'loot-filter')) await p.key(EDITOR)
  if (!await p.at('overlay', 'loot-filter', 8000)) throw new NotReached("the filter's window didn't open by its key")
  // It opens on the tab it was left on, and only Loot has the Strictness. That tab goes by its first page's name.
  if (!await p.at('overlay', 'ladder', 1500) && p.place('overlay', 'Your rules')) await p.tap('overlay', 'Your rules')
  if (!await p.at('overlay', 'ladder', 20000)) throw new NotReached("the filter wasn't read in 20 s")
  await sleep(700)
  // Its first opening has the tour over it.
  if (p.place('overlay', 'tour-done')) { await p.tap('overlay', 'tour-done'); await p.gone('overlay', 'tour-done') }
}
/** By its own cross: with it open its notes show in there. */
export async function shut (p) {
  if (!p.place('overlay', 'loot-filter')) { await p.overlay(true); await p.at('overlay', 'loot-filter', 1200) }
  if (p.place('overlay', 'loot-filter')) { await p.tap('overlay', 'close'); await p.gone('overlay', 'loot-filter') }
  await p.overlay(false)
}
/** All the game is sent for that long: a second time would come late. */
export async function sent (p, ms = 3500) {
  let all = ''
  for (const end = Date.now() + ms; Date.now() < end; await sleep(150)) all += ` ${await p.got()}`
  return all.trim().replace(/ +/g, ' ')
}
const LINE = `paste[/itemfilter ${NAME}]`
/** The line that has the game read it, once, and nothing else in the chat. */
export const once = got => got.split('paste[').length === 2 && got.includes(LINE)
/** A saved filter of this start, made if there's none yet, and the game told of it. */
export async function saved (p, ctx, s) {
  const file = await home(p, ctx, s)
  if (whole(file) && Number.isInteger(settings(s.kept, ctx.game).savedLevel)) return file
  await open(p)
  await p.tap('overlay', 'save')
  if (!await p.wait(() => whole(file), 30000, 200)) throw new NotReached(`the first save made no whole filter: ${size(file)}`)
  if (await p.at('overlay', 'new-file', 4000)) await p.tap('overlay', 'done')
  await sent(p)
  await shut(p)
  return file
}
export const word = (p, start) => { const w = p.places('overlay', 'words').find(a => a[0].startsWith(start)); return w ? w[0].slice(start.length).trim() : null }
let seed = 1
const AREAS = { 1: { act: '1_5_3', map: 'MapWorldsCemetery', town: '1_1_town' }, 2: { act: 'G3_2_1', map: 'MapBloomingField', town: 'G1_town' } }
export const enter = (ctx, s, where, level) => ctx.logged(s.kept, ctx.game, [`Generating level ${level} area "${AREAS[ctx.game][where]}" with seed ${++seed}`])

// Real items of each game.
const CURRENCY = { 1: ['items/currency-chaos.txt', 'Chaos Orb'], 2: ['poe2/SanguarThread.txt', 'Sanguar Thread'] }
const STEPS = ['Small', 'Normal', 'Decent', 'Big', 'Tink']
const RARE = { 1: ['items/rare-ring.txt', 'Woe Loop'], 2: ['poe2/HighDamageRareItem.txt', 'Dragon Core'] }
/** Alt + F on an item: what the card is headed, or null. */
async function card (p, [file, name]) {
  await p.item(file)
  await p.key(CARD)
  const up = await p.wait(() => word(p, 'card: ')?.startsWith(name) && word(p, 'card says: '), 15000)
  if (up && await p.at('overlay', 'tour-done', 600)) { await p.tap('overlay', 'tour-done'); await p.gone('overlay', 'tour-done') }
  return up
}
/** An Orb of Annulment's price, times that, in this start's own answers. */
export function price (web, game, by) {
  const f = path.join(web, game === 2 ? 'poe2-ninja/Currency.json' : 'native/overviews.json')
  const all = JSON.parse(fs.readFileSync(f, 'utf8'))
  let n = 0
  const walk = v => {
    if (!v || typeof v !== 'object') return
    if (game === 1 && v.name === 'Orb of Annulment' && 'chaos' in v) { v.chaos *= by; n++ } else if (game === 2 && v.id === 'annul' && 'primaryValue' in v) { v.primaryValue *= by; n++ }
    for (const x of Object.values(v)) walk(x)
  }
  walk(all)
  if (!n) throw new NotReached('no Orb of Annulment among the saved prices')
  fs.writeFileSync(f, JSON.stringify(all))
}
/** Where a place is once it has stood still for a second. */
async function still (p, name) {
  let was = null, since = 0
  await p.wait(() => {
    const now = JSON.stringify(p.place('overlay', name))
    if (now !== was) [was, since] = [now, Date.now()]
    return now !== 'null' && Date.now() - since > 1000
  }, 10000)
  return p.place('overlay', name)
}
const near = (a, b, by = 4) => !!a && !!b && a.every((v, i) => Math.abs(v - b[i]) <= by)
const at = b => (b ? b.map(Math.round).join(',') : 'nowhere')

export const area = (name, before, parts, more = {}) => ({
  name, page: true, start: 60000,
  open: start(({ game, repo }) => ({ run: 'filter', title: `Woke filter ${game}`, page: false, saved: true, change: withFilter, before: kept => { fs.mkdirSync(gameFolder(kept, game), { recursive: true }); before?.(kept, game, repo) }, ...more })),
  parts
})
export const mine = (kept, game) => fs.writeFileSync(path.join(gameFolder(kept, game), `${NAME}.filter`), MINE)

/** The key that closed the overlay is let go in the game. After the mouse was on an icon there, its next press has to count. */
const closing = part('closing-key-after-a-hover', 120, "The filter's window opened by its key and shut by its X, one press of Shift + Space goes back to the game, and so does one Escape: also when the mouse was on an icon of the dock before.", 'Shut from the other windows: the key is lost or not whatever was open.', async (p, finds, ctx, s) => {
  const file = await home(p, ctx, s)
  await open(p)
  await p.tap('overlay', 'save')
  if (!await p.wait(() => whole(file), 30000, 200)) throw new NotReached(`the first save made no whole filter: ${size(file)}`)
  if (await p.at('overlay', 'later', 4000)) await p.tap('overlay', 'later')
  const cross = async () => { await p.tap('overlay', 'close'); if (!await p.gone('overlay', 'loot-filter')) throw new NotReached("the window's X didn't shut it") }
  await cross()
  await p.got()
  for (const [key, name] of [['Shift+Space', 'Shift + Space'], ['Escape', 'Escape']]) {
    const once = async when => {
      await p.key(key)
      const shut = await p.wait(() => p.front(), 2000)
      let more = ''
      if (!shut) { await p.key(key); more = await p.wait(() => p.front(), 2000) ? 'the second press did it' : "a second press didn't either" }
      finds.check(`${name} goes back to the game at its first press${when}`, shut, more)
      if (!shut && !await p.front()) await p.overlay(false)
      if (!await p.front()) throw new NotReached('the overlay stays open')
    }
    // Closed by that key: this is the press that is let go in the game. The filter's own key is only heard there, as in today's app.
    if (await p.front()) { await open(p); await cross() }
    await once('')
    const icon = await p.at('dock', 'icon loot-filter', 5000)
    if (!icon) throw new NotReached('no Loot filter icon over the game')
    await p.act(`move ${middle(icon).map(Math.round).join(' ')}`)
    if (!finds.check('the icon opens its card while you play', await p.at('dock', 'card loot-filter'))) return
    await p.act('move 5 5')
    await p.gone('dock', 'card loot-filter')
    await sleep(300)
    await open(p)
    await cross()
    await once(', also after the mouse was on an icon')
  }
  const got = await p.got()
  finds.check('and the game got none of the keys', !got, got)
}, { covers: [] })

export default [
  area('filter-closing-key', null, [closing]),
  area('filter-window', null, [
    // The sample of WRITING-PARTS.md: opened from a named place, seen in the log and in a picture, shut.
    part('filter-help-page', 40, "The ? of the filter's window opens the page on how it works, and Close brings the window back.", "What the page says isn't read, and its Show me buttons aren't pressed.", async (p, finds) => {
      await p.got()
      await p.key(EDITOR)
      if (!finds.check('its key opens the window', await p.at('overlay', 'loot-filter', 8000))) return
      // Read and drawn, a moment after the window.
      if (!finds.check('the filter is read', await p.at('overlay', 'how', 8000))) return
      await sleep(800)
      const before = await p.shot('help-before')

      await p.tap('overlay', 'how')
      const page = await p.at('overlay', 'filter-help')
      if (!finds.check('the ? opens the page', page)) return
      await p.act('move 5 5')
      await sleep(500)
      const open = await p.shot('help-open'), came = open.changed(before, grown(page, -6))
      finds.check('the page is drawn there', came.all > 10000 && came.share > 0.1, `${Math.round(came.share * 100)} % of ${JSON.stringify(page)} changed`)

      await p.tap('overlay', 'help-close')
      finds.check('Close shuts it', await p.gone('overlay', 'filter-help'))
      await p.act('move 5 5')
      await sleep(500)
      const went = (await p.shot('help-shut')).changed(open, grown(page, -6))
      finds.check('and the window is back', p.place('overlay', 'loot-filter') && went.share > 0.1, `${Math.round(went.share * 100)} % changed again`)

      await p.tap('overlay', 'close')
      finds.check("the window's own cross shuts it", await p.gone('overlay', 'loot-filter'))
      const got = await p.got()
      finds.check('the game got none of it', !got, got)
    }, { covers: [] }),
    part('filter-first-save', 120, "The first Save writes the whole filter to the made-up game's folder; its steps show, and only after \"I've done it\" the line that loads it is typed, once.", 'What the real game makes of the file.', async (p, finds, ctx, s) => {
      const file = await home(p, ctx, s)
      if (bytes(file)) throw new NotReached('a filter was there before the first save')
      await p.got()
      await open(p)
      finds.check('opening the window writes nothing', !bytes(file), size(file))
      await p.tap('overlay', 'save')
      const text = await p.wait(() => whole(file), 30000, 200)
      if (!finds.check('Save writes the whole filter', text, size(file))) return
      finds.check('at the Strictness of a new player', strict(text) === 1 && settings(s.kept, ctx.game).savedLevel === 1, text.split('\n', 2)[1])
      if (!finds.check('the steps for a new file show', await p.at('overlay', 'new-file', 5000))) return
      await p.keep('steps')
      const early = await sent(p, 1500)
      finds.check('nothing is typed before they are done', !early, early)
      await p.tap('overlay', 'done')
      const got = await sent(p)
      finds.check('then the line is typed once', once(got), got)
      await shut(p)
    }, { covers: [] }),
    part('auto-strictness', 120, 'Not within a map but in town after it the filter goes to the Strictness for that map and is saved so, with a note; its Undo brings the old one back and holds auto. The game gets no key.', '', async (p, finds, ctx, s) => {
      const file = await saved(p, ctx, s), level = () => settings(s.kept, ctx.game).savedLevel, was = level()
      const top = ctx.game === 2 ? 80 : 83
      await p.got()
      enter(ctx, s, 'map', top)
      await sleep(6500)
      finds.check('in the map it stays as it was', level() === was && strict(whole(file)) === was, `${LEVELS[was]}, then ${LEVELS[level()]}`)
      p.mark()
      enter(ctx, s, 'town', 1)
      const now = await p.wait(() => level() > was && strict(whole(file)) === level() && level(), 25000)
      if (!finds.check('in town it goes stricter, in the file too', now, `${LEVELS[was]}, then ${LEVELS[level()]}`)) return
      const said = `${LEVELS[now]}, for area level ${top} maps`
      finds.check('a note says so', await p.wait(() => p.said(`Loot filter: ${said}`), 3000), said)
      await p.overlay(true)
      const z = p.ctx.screen.dpi / 96, mid = b => b[1] + b[3] / 2
      const undo = await p.wait(() => {
        const note = p.places('overlay', 'words').find(w => w[0].includes(said))?.[1]
        return note && p.places('overlay').find(a => a[0] === 'button undo' && a[1][0] >= note[0] && a[1][0] < note[0] + 360 * z && Math.abs(mid(a[1]) - mid(note)) < 25 * z)?.[1]
      }, 2500)
      if (finds.check('its note has an Undo', undo, p.places('overlay', 'words').map(w => w[0]).slice(0, 8).join(' | '))) {
        await p.click(middle(undo))
        finds.check('Undo brings the old Strictness back, in the file too', await p.wait(() => level() === was && strict(whole(file)) === was, 25000), `${LEVELS[level()]}`)
        finds.check('and auto waits from then on', await p.wait(() => settings(s.kept, ctx.game).strictAuto?.paused === true, 3000))
      }
      await p.overlay(false)
      const got = await p.got()
      finds.check('the game got no key', !got, got)
    }),
    part('area-level', 90, "The item card goes by the area you're in: the same rare is the levelling rules' in an act, and not in a map.", "The rules themselves: they're compared with today's elsewhere.", async (p, finds, ctx, s) => {
      const why = {}
      for (const [where, level] of [['act', 40], ['map', 68], ['map', 83]]) {
        enter(ctx, s, where, level)
        await sleep(1200)
        if (!finds.check(`the card opens at area level ${level}`, await card(p, RARE[ctx.game]), word(p, 'card: ') ?? 'no card')) return
        await sleep(500)
        why[level] = word(p, 'card why: ')
        await p.keep(`level-${level}`)
        await p.key('Escape')
        if (!finds.check('and Escape shuts it', await p.wait(() => word(p, 'card: ') === null, 3000))) return
      }
      const told = JSON.stringify(why)
      finds.check('in an act the levelling rules decide', /levelling rules/.test(why[40] ?? ''), told)
      finds.check('in maps they have no say', why[68] && why[83] && !/levelling rules/.test(why[68] + why[83]), told)
    }),
    part('filter-level-keys', 120, 'The keys for stricter and looser go one step each and save it. Out in a map nothing is typed; in town each press types the line once.', '', async (p, finds, ctx, s) => {
      const file = await saved(p, ctx, s), level = () => settings(s.kept, ctx.game).savedLevel, was = level()
      const press = async (key, to, name) => {
        p.mark()
        await p.got()
        await p.key(key)
        const ok = await p.wait(() => level() === to && strict(whole(file)) === to, 25000)
        finds.check(`${name}: one step, in the file too`, ok, `${LEVELS[was]}, then ${LEVELS[level()]}, the file ${LEVELS[strict(whole(file))]}`)
        finds.check(`${name}: it says so`, p.said(`Loot filter: ${LEVELS[to]}`))
        return sent(p)
      }
      enter(ctx, s, 'map', 75)
      await sleep(1000)
      let got = await press(STRICTER, was + 1, 'stricter in a map')
      finds.check('out in a map nothing is typed', !got, got)
      enter(ctx, s, 'town', 1)
      await sleep(1000)
      got = await press(STRICTER, was + 2, 'stricter in town')
      finds.check('in town the line is typed once', once(got), got)
      got = await press(LOOSER, was + 1, 'looser')
      finds.check('and once for looser', once(got), got)
      await press(LOOSER, was, 'looser again')
    }, { covers: [] }),
    part('filter-level-keys/quickly', 90, 'Stricter pressed three times in a second goes three steps, and the file ends on the last.', '', async (p, finds, ctx, s) => {
      const file = await saved(p, ctx, s), level = () => settings(s.kept, ctx.game).neversink?.level, was = level()
      if (!Number.isInteger(was) || was > 3) throw new NotReached(`no three steps left from ${LEVELS[was]}`)
      enter(ctx, s, 'map', 75)
      await sleep(1000)
      for (let i = 0; i < 3; i++) { await p.key(STRICTER); await sleep(260) }
      finds.check('three steps are taken', await p.wait(() => level() === was + 3, 5000), `${LEVELS[was]}, then ${LEVELS[level()]}`)
      finds.check('the file has the last one', await p.wait(() => strict(whole(file)) === was + 3, 25000), LEVELS[strict(whole(file))])
      await sent(p)
    }, { covers: [] }),
    part('alt-f-card', 180, "The card names the item and what the filter does with it; its number keys and tiles change that, its Undo takes it back, and Save has it in the file. It's as wide as you drag it, Go to rule opens the window, and pressed on the card itself it says to go to the game first.", '', async (p, finds, ctx, s) => {
      const file = await saved(p, ctx, s), item = CURRENCY[ctx.game], says = () => word(p, 'card keys: ')
      enter(ctx, s, 'town', 1)
      await p.got()
      if (!finds.check(`it opens on ${item[1]}`, await card(p, item), word(p, 'card: ') ?? 'no card')) return
      const first = says()
      await p.keep('card')
      // By name: the step lit is that of the rebuilt filter, a moment after the key, and until then the one before.
      for (const [i, step] of STEPS.entries()) {
        const was = says()
        await p.key(`${i + 1}`)
        finds.check(`key ${i + 1} sets ${step}`, was !== step && await p.wait(() => says() === step, 8000), `${was}, then ${says()}`)
      }
      await p.key('0')
      finds.check('key 0 hides it', await p.wait(() => /hid/i.test(says() ?? ''), 4000), says())
      await p.keep('hidden')
      await p.tap('overlay', 'undo')
      finds.check('Undo takes that back', await p.wait(() => says() === STEPS[4], 8000), says())
      await p.tap('overlay', 'key-9')
      finds.check('the first tile gives it back to its price', await p.wait(() => says() === first, 8000), `${first}, now ${says()}`)
      await p.tap('overlay', 'key-0')
      finds.check('the tile 0 hides it too', await p.wait(() => /hid/i.test(says() ?? ''), 4000), says())
      let got = await p.got()
      finds.check('the game copied the item once, for Alt + F, and got none of the keys', got === 'Ctrl+C', got)

      // The rebuilt filter brings a banner to the card, which makes it taller: only then it stands still.
      await p.at('overlay', 'banner-save', 8000)
      const wide = await still(p, 'card-right')
      if (wide) {
        const [x, y] = middle(wide).map(Math.round)
        await p.act(`drag ${x} ${y} ${x + 90} ${y}`)
        // Its height stays its own, as in today's app: where a line needs less room, the wider card is lower, around the same middle.
        const mid = b => b[1] + b[3] / 2
        finds.check('its edge drags it wider', await p.wait(() => { const b = p.place('overlay', 'card-right'); return b && near([b[0], mid(b), b[2], 0], [wide[0] + 90, mid(wide), wide[2], 0], 6) }, 3000), `${at(wide)}, then ${at(p.place('overlay', 'card-right'))}`)
      } else finds.check('its right edge is there', false)

      p.mark()
      await p.key(CARD)
      finds.check('on the card itself the key says to go to the game first', await p.wait(() => p.said('Click into the game first'), 3000))

      finds.check('until it is saved the file has the old step', stepOf(whole(file), item[1]) !== 'hidden', stepOf(whole(file), item[1]))
      await p.got()
      await p.tap('overlay', 'save')
      finds.check('Save has it in the file', await p.wait(() => stepOf(whole(file), item[1]) === 'hidden', 25000), stepOf(whole(file), item[1]))
      got = await sent(p)
      finds.check('and has the game read it, once', once(got), got)

      if (!await card(p, item)) return finds.check('it opens again', false)
      finds.check('it opens again with what was saved', /hid/i.test(says() ?? ''), says())
      const go = await p.at('overlay', 'go', 1500)
      if (finds.check('it has Go to rule', go)) {
        await p.tap('overlay', 'go')
        finds.check('that opens the window', await p.at('overlay', 'loot-filter', 8000) && await p.wait(() => word(p, 'card: ') === null, 2000))
        await sleep(1200)
        await p.keep('rule')
      }
      await shut(p)
    }),
    part('filter-place', 180, 'Dragged by its title and by every edge and corner, the window moves or grows on that side alone; small it is its title, and comes back as it was. After Escape it opens as it was left.', '', async (p, finds) => {
      const z = p.ctx.screen.dpi / 96, box = () => p.place('overlay', 'loot-filter')
      const settled = async () => { await sleep(500); return box() }
      const drag = async (from, d) => { await p.act(`drag ${from.map(Math.round).join(' ')} ${Math.round(from[0] + d[0])} ${Math.round(from[1] + d[1])}`); return settled() }
      await open(p)
      const own = await settled()
      const title = b => [b[0] + b[2] * 0.2, b[1] + 20 * z]
      let b = await drag(title(own), [-90, 24])
      const there = [own[0] - 90, own[1] + 24, own[2], own[3]]
      if (!finds.check('its title drags it', near(b, there), `${at(own)}, then ${at(b)}`)) return
      const X = { left: v => v[0] + 2, mid: v => v[0] + v[2] / 2, right: v => v[0] + v[2] - 3 }, Y = { top: v => v[1] + 2, mid: v => v[1] + v[3] / 2, bottom: v => v[1] + v[3] - 3 }
      for (const [name, x, y, dx, dy] of [['right', 'right', 'mid', -120, 0], ['bottom', 'mid', 'bottom', 0, -90], ['left', 'left', 'mid', 50, 0], ['top', 'mid', 'top', 0, 40], ['bottom right', 'right', 'bottom', 60, 40], ['top left', 'left', 'top', -40, -30], ['top right', 'right', 'top', -30, 20], ['bottom left', 'left', 'bottom', 30, -20]]) {
        const v = b, want = [...v]
        if (x === 'left') { want[0] += dx; want[2] -= dx } else if (x === 'right') want[2] += dx
        if (y === 'top') { want[1] += dy; want[3] -= dy } else if (y === 'bottom') want[3] += dy
        b = await drag([X[x](v), Y[y](v)], [dx, dy])
        finds.check(`the ${name} ${x === 'mid' || y === 'mid' ? 'edge' : 'corner'} moves alone`, near(b, want), `${at(v)}, then ${at(b)}, wanted ${at(want)}`)
        if (!b) return
      }
      await p.keep('sized')
      await p.tap('overlay', 'small')
      const bar = await p.wait(() => box() && box()[3] < 60 * z && box(), 3000)
      finds.check('small it is its title alone', bar, at(box()))
      await p.keep('small')
      await p.tap('overlay', 'small')
      finds.check('and comes back as it was', await p.wait(() => near(box(), b), 3000), `${at(b)}, then ${at(box())}`)
      await p.click(title(b)); await p.click(title(b))
      finds.check('its title clicked twice does the same', await p.wait(() => box() && box()[3] < 60 * z, 3000), at(box()))
      if (box()?.[3] < 60 * z) { await p.tap('overlay', 'small'); await p.wait(() => near(box(), b), 3000) }

      await p.key('Escape')
      finds.check('Escape goes back to the game', await p.wait(() => p.front(), 3000) && await p.gone('overlay', 'loot-filter'))
      await open(p)
      finds.check('opened again it is where it was', near(await settled(), b), `${at(b)}, then ${at(box())}`)
      await p.key('Escape')
    }, { covers: [] }),
    part('filter-window', 120, 'Moved and sized, the window stands there after a restart too; Reset size of its title\'s menu gives the first size back and leaves it in its place.', '', async (p, finds, ctx) => {
      const z = p.ctx.screen.dpi / 96, box = q => q.place('overlay', 'loot-filter')
      const settled = async q => { await sleep(600); return box(q) }
      await open(p)
      let b = await settled(p)
      const title = v => [v[0] + v[2] * 0.2, v[1] + 20 * z].map(Math.round), first = b
      await p.act(`drag ${title(b).join(' ')} ${title(b)[0] + 60} ${title(b)[1] - 20}`)
      b = await settled(p)
      const from = [b[0] + b[2] - 3, b[1] + b[3] - 3].map(Math.round)
      await p.act(`drag ${from.join(' ')} ${from[0] - 110} ${from[1] - 70}`)
      const v = await settled(p)
      if (!finds.check('it moves and takes another size', near(v, [b[0], b[1], b[2] - 110, b[3] - 70]) && !near(v, first, 30), `${at(first)}, then ${at(v)}`)) return
      const q = await ctx.again()
      await open(q)
      finds.check('after a restart it stands there, as big', near(await settled(q), v), `${at(v)}, then ${at(box(q))}`)
      await q.keep('restarted')
      await q.act(`right ${title(v).join(' ')}`)
      const menu = await q.at('overlay', 'menu', 3000)
      if (!finds.check("its title has a menu", menu)) return
      const reset = q.inside('overlay', menu, '2')
      if (!finds.check('with Reset size in it', reset, q.places('overlay').map(a => a[0]).slice(-8).join(', '))) return
      await q.click(middle(reset))
      const now = await settled(q)
      finds.check('Reset size gives another size at the same place', now && near(now.slice(0, 2), v.slice(0, 2)) && now[2] > v[2] + 40, `${at(v)}, then ${at(now)}`)
      await shut(q)
    }, { covers: ['filter-window', 'filter-window/edges'] })
  ]),
  area('filter-others-file', mine, [
    part('filter-in-the-game-folder', 180, "Somebody else's filter by our file's name stays until Save. It's copied first, to the byte, that copy outlives a second save, and the clock in the foot puts it back, where it stays over a restart. The key and the button that load the filter type the line once a press.", 'What the real game makes of the file.', async (p, finds, ctx, s) => {
      const file = await home(p, ctx, s), same = () => !!bytes(file)?.equals(MINE)
      const kept = () => copies(s.kept, ctx.game), told = () => `${kept().length} kept, of ${kept().map(b => b.length).join(', ')} bytes; his has ${MINE.length}`
      if (!finds.check("the start left the other's filter alone", same(), size(file))) return
      await p.got()
      await open(p)
      await sleep(3000)
      finds.check("the window open, the other's filter is as it was", same(), size(file))
      finds.check('and a bar says that it stays till Save', /stays as it is until/.test(word(p, 'bar: ') ?? ''), word(p, 'bar: '))
      await p.keep('stays')
      await p.tap('overlay', 'save')
      if (!finds.check('Save writes the whole filter', await p.wait(() => whole(file), 30000, 200), size(file))) return
      finds.check('what lay there was kept, the same to the byte', kept().length === 1 && kept()[0].equals(MINE), told())
      let got = await sent(p)
      finds.check('and the game is told to read it, once', once(got), got)

      await shut(p)
      await p.got()
      await p.key(RELOAD)
      got = await sent(p)
      finds.check('the key that loads it types the line once', once(got), got)
      await open(p)
      await p.got()
      if (finds.check('the window has Reload now', await p.at('overlay', 'reload', 3000))) {
        await p.tap('overlay', 'reload')
        got = await sent(p)
        finds.check('and that types it once', once(got), got)
      }

      await open(p)
      const ladder = p.place('overlay', 'ladder')
      await p.click([ladder[0] + ladder[2] * 3.5 / 7, ladder[1] + ladder[3] / 2])
      await p.at('overlay', 'changes', 3000)
      await p.tap('overlay', 'save')
      finds.check('a second save goes over ours', await p.wait(() => strict(whole(file)) === 3, 30000), LEVELS[strict(whole(file))])
      finds.check('and keeps the one copy as it was', kept().length === 1 && kept()[0].equals(MINE), told())
      await sent(p)

      await open(p)
      if (!finds.check('the foot has a clock for old filters', await p.at('overlay', 'before', 3000))) return
      await p.tap('overlay', 'before')
      const menu = await p.at('overlay', 'menu', 3000), row = menu && await p.wait(() => p.inside('overlay', menu, '1'), 1500)
      if (!finds.check('it lists the one kept', row, p.places('overlay').map(a => a[0]).slice(-6).join(', '))) return
      await p.keep('kept')
      await p.click(middle(row))
      finds.check('picked, it is back to the byte', await p.wait(same, 10000), size(file))
      await sleep(2500)
      await shut(p)
      const q = await ctx.again()
      await sleep(12000)
      finds.check('and a start of the app leaves it alone', same(), size(file))
      await q.got()
    }, { covers: ['filter-in-the-game-folder', 'reload-filter'] })
  ]),
  // A file where the copies' folder would be: no copy can be made.
  area('filter-no-copy', (kept, game) => { mine(kept, game); fs.writeFileSync(path.join(kept, 'filters-before'), 'in the way') }, [
    part('filter-no-copy-no-write', 90, "Where somebody else's filter can't be copied first, Save doesn't touch it and says so; once it can, Save works.", '', async (p, finds, ctx, s) => {
      const file = await home(p, ctx, s), same = () => !!bytes(file)?.equals(MINE)
      if (!finds.check("the start left the other's filter alone", same(), size(file))) return
      await p.got()
      await open(p)
      await p.tap('overlay', 'save')
      await sleep(8000)
      finds.check("Save leaves the other's filter as it was", same(), size(file))
      const bar = word(p, 'bar: ')
      finds.check('and a bar says what is wrong', bar && !/stays as it is|changed outside|put your old/.test(bar), bar)
      finds.check('nothing is there of a save half made', fs.readdirSync(path.dirname(file)).join() === path.basename(file), fs.readdirSync(path.dirname(file)).join(', '))
      await p.keep('not-saved')
      let got = await p.got()
      finds.check('and the game is told nothing', !got, got)
      fs.rmSync(path.join(s.kept, 'filters-before'))
      await open(p)
      await p.tap('overlay', 'save')
      finds.check('with room for the copy it saves', await p.wait(() => whole(file), 30000, 200), size(file))
      finds.check('and the copy is there, to the byte', copies(s.kept, ctx.game).some(b => b.equals(MINE)))
      got = await sent(p)
      await shut(p)
    }, { covers: [] })
  ]),
  area('filter-prices', null, [
    part('filter-price-refresh', 240, "New prices reach the saved filter by themselves: an Orb of Annulment worth 8 times as much goes up a step, and nothing is typed. Over somebody else's filter by that name they are never written, until Save.", '', async (p, finds, ctx, s) => {
      const ORB = 'Orb of Annulment', file = await saved(p, ctx, s), was = stepOf(whole(file), ORB), wrote = fs.statSync(file).mtimeMs
      if (!/^s[1-4]$/.test(was ?? '')) throw new NotReached(`an ${ORB} is at ${was}: no step left to go up`)
      let q = await ctx.again({ saved: web => price(web, ctx.game, 8) }), from = Date.now()
      const up = await q.wait(() => { const now = stepOf(whole(file), ORB); return now && now !== was && now }, 90000, 300), took = Date.now() - from
      if (!finds.check('the dearer orb goes up in the file', up > was, `${was}, then ${stepOf(whole(file), ORB)}`)) return
      finds.check('which is newer', fs.statSync(file).mtimeMs > wrote)
      let got = await sent(q, 2000)
      finds.check('and nothing is typed', !got, got)
      const errors = () => s.player.session.log.concat(q.session.log).filter(l => /app: loot filter:/.test(l))
      finds.check('the log has no error of the filter', !errors().length, errors().join(' '))

      q = await ctx.again({ saved: web => price(web, ctx.game, 1 / 8), before: kept => mine(kept, ctx.game) })
      if (!finds.check("the start left somebody else's filter alone", bytes(file)?.equals(MINE), size(file))) return
      from = Date.now()
      // Twice what it took before, and no less than its longest wait.
      const wait = Math.min(45000, Math.max(20000, took * 2))
      await q.wait(() => !bytes(file)?.equals(MINE), wait, 200)
      finds.check("over somebody else's filter they don't go", bytes(file)?.equals(MINE), `${size(file)} after ${Math.round((Date.now() - from) / 1000)} s`)
      finds.check('and no copy is made of it', !copies(s.kept, ctx.game).length)
      await q.filters(gameFolder(s.kept, ctx.game))
      await open(q)
      finds.check('a bar says why they wait', /changed outside this app, so new prices wait/.test(word(q, 'bar: ') ?? ''), word(q, 'bar: '))
      await q.tap('overlay', 'save')
      finds.check('Save brings them, with the orb back down', await q.wait(() => stepOf(whole(file), ORB) === was, 30000), `${was}, now ${stepOf(whole(file), ORB)}`)
      finds.check("and the other's filter was kept, to the byte", copies(s.kept, ctx.game).some(b => b.equals(MINE)))
      await sent(q)
      await shut(q)
    })
  ], { saved: () => {} })
]
