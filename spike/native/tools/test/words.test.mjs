// The owner's rules for words: labels only, short, plain, nothing about the app's insides. They were written down
// and texts that broke them came back with every feature, so this reads every text the app can show.
//
// A text failed here? Cut it, or say it shorter (handbook/wording.md). If it must stay as it is, `words-kept.json` takes
// it with the reason why. A kept text that is gone or was put right has to leave the list again.
// `names-owed.json` has the names, buttons and grey lines from before they were checked. Nothing may be added to it.
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import { execFileSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { REFUSED, kindOf, placed, wrongName } from './names.mjs'
import { changes, foundNames, shrunk } from '../words.mjs'
import { captions, found, prose, strings, wrong } from './words.mjs'

const NATIVE = fileURLToPath(new URL('../../', import.meta.url))
const OWED = JSON.parse(fs.readFileSync(new URL('./names-owed.json', import.meta.url), 'utf8'))
const KEPT = JSON.parse(fs.readFileSync(new URL('./words-kept.json', import.meta.url), 'utf8'))

test('every text of the app is short and plain, or kept for a reason', () => {
  const { out, read } = found(NATIVE), names = foundNames(NATIVE)
  assert.ok(read.files > 800 && read.texts > 2500, `only ${read.texts} texts in ${read.files} files read`)
  const kept = new Set(KEPT.map(k => `${k.file}|${k.text}`)), now = new Set([...out, ...names].map(o => `${o.file}|${o.text}`))
  assert.deepEqual(out.filter(o => !kept.has(`${o.file}|${o.text}`)).map(o => `${o.file}:${o.line} ${o.why}: ${o.text}`), [], 'cut these or say them shorter')
  assert.deepEqual(KEPT.filter(k => !now.has(`${k.file}|${k.text}`)).map(k => `${k.file}: ${k.text}`), [], 'take these out of words-kept.json: they are gone or right now')
  const owed = new Set(OWED.map(k => `${k.file}|${k.text}`))
  assert.deepEqual(names.filter(o => !kept.has(`${o.file}|${o.text}`) && !owed.has(`${o.file}|${o.text}`)).map(o => `${o.file}:${o.line} ${o.why}: ${o.text}`), [], 'a short name the game or the trade site uses, or nothing (handbook/wording.md)')
  assert.equal(OWED.length - shrunk(OWED, names).length, 0, 'some of names-owed.json are gone or right now: node tools/words.mjs shrink, and commit it')
  assert.deepEqual(KEPT.filter(k => !k.why?.trim()).map(k => k.text), [], 'say why these stay')
})
test('names-owed.json only gets shorter', t => {
  let was
  try { was = JSON.parse(execFileSync('git', ['show', 'origin/master:spike/native/tools/test/names-owed.json'], { cwd: NATIVE, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] })) } catch { return t.skip('master has none here') }
  const had = new Set(was.map(k => `${k.file}|${k.text}`))
  assert.deepEqual(OWED.filter(k => !had.has(`${k.file}|${k.text}`)).map(k => `${k.file}: ${k.text}`), [], 'shorten these, or keep them in words-kept.json with a reason')
})
test('it knows a name from a hover, and a button from a grey line', () => {
  const kinds = code => placed(code).map(s => [kindOf(s), s.text])
  assert.deepEqual(kinds('row("Lines", "How far apart", x)'), [['label', 'Lines'], ['line', 'How far apart']])
  assert.deepEqual(kinds('widgets::button("undo").px(px(4.)).child(if on { "Do" } else { "Undo" }).tooltip(tip("Back one step"))'), [['inside', 'undo'], ['button', 'Do'], ['button', 'Undo'], ['passes', 'Back one step']].map(([k, t], i) => i ? [k, t] : ['button', t]))
  assert.deepEqual(kinds('div().child(div().text_color(DIM).child("What this will do for you"))'), [['line', 'What this will do for you']])
  assert.deepEqual(kinds('div().text_color(DIM).child("{n} of {m} shown")'), [['', '{n} of {m} shown']])
  assert.deepEqual(kinds('empty("No sales yet")'), [['empty', 'No sales yet']])
  assert.deepEqual(kinds('eprintln!("Could not read it")'), [['inside', 'Could not read it']])
  assert.deepEqual(wrongName('label', 'Item Highlight'), [])
  assert.match(wrongName('label', 'Box around your item').join(), /Highlight/)
  assert.match(wrongName('label', 'Close after Travel to Hideout').join(), /5 words, 4 at most/)
  assert.match(wrongName('empty', 'No sales yet. Sell something.').join(), /second sentence/)
  assert.match(wrongName('passes', 'Untick every mod').join(), /"deselect"/)
  assert.deepEqual(wrongName('button', 'Apply {ticked}'), [])
  // Every name has the game's capitals; a state and a hover don't.
  assert.match(wrongName('menu', 'Pin to the toolbar').join(), /"Pin to the Toolbar"/)
  for (const [kind, text] of [['menu', 'Pin to the Toolbar'], ['label', 'Loot per Map'], ['button', 'Turn On'], ['label', 'Opens poe.ninja'], ['label', 'Not signed in'], ['passes', 'Move it up']]) assert.deepEqual(wrongName(kind, text), [], text)
  for (const [, say] of REFUSED) assert.deepEqual(wrongName('passes', say.match(/"([^"]+)"/)?.[1] ?? ''), [])
})
test('a branch\'s texts are told from what moved or stayed', () => {
  const at = f => `spike/native/crates/panel/src/${f}.rs`, { come, gone } = changes([
    { file: at('a'), was: 'f("Stays here"); head("Box round it"); f("Moves over"); f("Is gone")', now: 'f("Stays here"); head("Box")' },
    { file: at('b'), was: '', now: 'f("Moves over"); label("All New")' }, { file: 'release-notes/x.md', was: '', now: '- It is so.' }])
  assert.deepEqual(come.map(t => [t.text, t.old]), [['Box', 'Box round it'], ['All New', undefined], ['- It is so.', undefined]])
  assert.deepEqual(gone.map(t => t.text), ['Is gone'])
})
test('it sees what it is there for', () => {
  const long = 'Your edits are a list of changes and the app puts each of them back on our filter every time it opens, so that they all stay with you for good.'
  assert.match(wrong(long)[0], /words in one go/)
  assert.deepEqual(wrong('Hover it for top prices.'), [])
  assert.match(wrong('One is this; two is that; three is the other.').join(), /semicolons/)
  assert.match(wrong("Off: the filter's plain rules decide").join(), /plain rules/)
  assert.match(wrong('Magic items only. The wheel picks another rarity.').join(), /The wheel/)
  assert.match(wrong('Only corrupted gems. Click to hide them.').join(), /Click to/)
  assert.deepEqual(wrong('Magic items only\n[[Scroll]] to change'), [])
  assert.deepEqual(captions('.shown(|_| "Shown in the tray and on the overlay.".into())'), ['Shown in the tray and on the overlay.'])
  assert.deepEqual(captions('.shown(move |see| format!("{} runs", n))'), [])
  assert.ok(prose('Moves an item once its new price has held a day.') && !prose('(?i)^Expedition is the'))
  assert.deepEqual(strings('// "no"\nlet a = \'"\'; f("yes \\"it\\" is")\n#[cfg(test)]\nmod tests {\n g("no")').map(s => [s.line, s.text]), [[2, 'yes "it" is']])
})
