// The parts of parts/craft-windows.mjs over a made-up app that is right, and then wrong in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/craft-windows.mjs')
const WRONG = {
  'craft-item': [['nameless', /with the item/], ['no-tip', /tooltip has its name/], ['unsaved', /which is kept/], ['same-mods', /has other mods/], ['undo-wrong', /Undo goes one back/], ['old-item', /Alt \+ C on another item/], ['stays', /goes with the overlay/], ['forgets', /still in your hand/]],
  'craft-scratch': [['no-find', /typing leaves/], ['no-filter', /the search leaves/], ['no-add', /puts it on the item/], ['no-remove', /takes it off/]],
  'craft-pin': [['unsaved', /the pin is kept/], ['pin-goes', /it stays/], ['unseen', /on the screen/], ['tip-stays', /no tooltip is left/], ['tip-in-play', /no tooltip is left/], ['swallows', /reaches the game/], ['catches', /does nothing in it/], ['holds', /out of your hand/], ['stays', /then it goes/]],
  'lab-gems': [['no-tip', /its tooltip/], ['unsaved', /is kept/], ['no-least', /a least profit leaves out/], ['forgets', /after a restart/]],
  'lab-gems-card': [['no-icon', /no lab icon/], ['no-gems', /the dearest gem/], ['icon-stays', /at home it goes/]]
}
describe('Craft and Lab gems', { concurrency: 8 }, () => {
  for (const [id, wrong] of Object.entries(WRONG)) {
    for (const game of id.startsWith('craft') ? [1, 2] : [1]) test(`${id} passes with an app that is right, PoE ${game}`, async () => {
      const r = await playPart(id, game, app)
      assert.equal(r.result, 'PASS', `${r.why}\n${r.said}`)
    })
    for (const [how, why] of wrong) test(`${id} fails with one that is wrong: ${how}`, async () => {
      const r = await playPart(id, 1, app, how)
      assert.notEqual(r.result, 'PASS', r.said)
      assert.match(r.why, why)
    })
  }
})
