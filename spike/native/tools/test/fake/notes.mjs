// A made-up app for `notes-with-no-item` of parts/play-keys.mjs. `how` has it do one thing wrong.
import fs from 'node:fs'

const NO_ITEM = 'No item under the mouse. Hover over an item and try again.', NO_PAGE = "Woke can't read this item yet, so it can't find its page."
const inside = ([x, y], [a, b, w, h]) => x >= a && x < a + w && y >= b && y < b + h

export default ({ how, say, where, gets }) => {
  const BOX = [700, 1200, 400, 40]
  let front = true, item = '', note = '', up = null, last = null
  const draw = () => where({ ...(up === 'window' ? { close: [100, 100, 20, 20] } : up ? { 'instant-name': [900, 700, 80, 20] } : {}) }, note ? { [note]: BOX } : {})
  const tell = words => {
    if (how === 'silent') return
    note = words
    if (how === 'takes-front') front = false
    if (how !== 'stays') setTimeout(() => { note = ''; draw() }, 1500)
  }
  const press = key => {
    gets('Ctrl+C')
    say(`hotkey ${key}`)
    if (key === 'Ctrl + D') {
      if (item) { last = up = /Divine/.test(item) ? 'card' : 'window'; front = false }
      else if (!last || how === 'forgets' || how === 'forgets-card' && last === 'card') tell(NO_ITEM)
      else { up = 'window'; front = false }
      if (how === 'both' && !item) tell(NO_ITEM)
    } else {
      if (item && how !== 'wakes') say('no page for the item of open-wiki')
      else if (item) say('tools: item-check opens the browser window, unseen')
      tell(item ? NO_PAGE : NO_ITEM)
    }
  }
  setTimeout(draw, 50)
  return {
    get front () { return front },
    set front (on) { front = on; up = null; setImmediate(draw) },
    heard (what, rest) {
      if (what === 'item') item = rest ? fs.readFileSync(rest, 'utf8') : ''
      if (what === 'click' && !(how === 'takes-clicks' && note && inside(rest.split(' ').map(Number), BOX))) gets('click')
      if (what === 'key') {
        if (rest === 'Ctrl+D') press('Ctrl + D')
        else if (rest === 'Ctrl+Alt+W') press('Ctrl + Alt + W')
        else if (rest === 'Ctrl+P') up = up ? null : how === 'no-pin' ? null : 'window'
        else if (rest === 'Escape') up = null
        else gets(rest)
      }
      setImmediate(draw)
    },
    picture: () => [10, 10, 10]
  }
}
