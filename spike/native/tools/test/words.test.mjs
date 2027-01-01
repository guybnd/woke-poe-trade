// The owner's rules for words: labels only, short, plain, nothing about the app's insides. They were written down
// and texts that broke them came back with every feature, so this reads every text the app can show.
//
// A text failed here? Cut it, or say it shorter. If it must stay as it is, `words-kept.json` takes it with the
// reason why. A kept text that is gone or was put right has to leave the list again.
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import { fileURLToPath } from 'node:url'
import { captions, found, prose, strings, wrong } from './words.mjs'

const NATIVE = fileURLToPath(new URL('../../', import.meta.url))
const KEPT = JSON.parse(fs.readFileSync(new URL('./words-kept.json', import.meta.url), 'utf8'))

test('every text of the app is short and plain, or kept for a reason', () => {
  const { out, read } = found(NATIVE)
  assert.ok(read.files > 800 && read.texts > 2500, `only ${read.texts} texts in ${read.files} files read`)
  const kept = new Set(KEPT.map(k => `${k.file}|${k.text}`)), now = new Set(out.map(o => `${o.file}|${o.text}`))
  assert.deepEqual(out.filter(o => !kept.has(`${o.file}|${o.text}`)).map(o => `${o.file}:${o.line} ${o.why}: ${o.text}`), [], 'cut these or say them shorter')
  assert.deepEqual(KEPT.filter(k => !now.has(`${k.file}|${k.text}`)).map(k => `${k.file}: ${k.text}`), [], 'take these out of words-kept.json: they are gone or right now')
  assert.deepEqual(KEPT.filter(k => !k.why?.trim()).map(k => k.text), [], 'say why these stay')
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
