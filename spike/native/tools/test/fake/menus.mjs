// A made-up app for `menu-on-empty-screen` of parts/menus.mjs. `how` has it do one thing wrong.
const CRAFT = 'woke-craft', MAP = 'woke-map-mods', FILTER = 'loot-filter'
const TOOL = { craft: CRAFT, 'map mods': MAP }, WINDOW = [300, 100, 500, 500]
const HAS = {
  check: { close: [780, 102, 16, 16], name: [310, 104, 100, 20], filters: [310, 200, 400, 300], pin: [740, 102, 16, 16], league: [420, 104, 80, 20], 'row-1': [310, 220, 400, 20] },
  [CRAFT]: { [CRAFT]: WINDOW, close: [780, 102, 16, 16], 'craft-type': [310, 140, 80, 20] },
  [MAP]: { [MAP]: WINDOW, close: [780, 102, 16, 16], 'rate-1': [310, 140, 40, 20] },
  [FILTER]: { [FILTER]: WINDOW, close: [780, 102, 16, 16], ladder: [310, 500, 200, 20], profile: [310, 140, 80, 20], find: [500, 140, 200, 20] }
}
const BAR = { 'all-tools': [10, 100, 34, 34], grip: [10, 300, 34, 14] }
/** What a press on it opens: a click, or the right button. */
const OPENS = { click: { league: 'league-menu', 'craft-type': 'craft-types', profile: 'profiles', 'all-tools': 'popup' }, right: { 'row-1': 'menu', 'rate-1': 'rate', grip: 'popup' } }

export default ({ how, where, gets }) => {
  let front = true, up = null, menu = null, pinned = false, places = {}
  const draw = () => { places = front ? (pinned ? HAS.check : {}) : { ...BAR, ...HAS[up], ...(menu ? { [menu]: [320, 170, 150, 100] } : {}) }; where(places) }
  const leave = () => { front = true; menu = null; if (up === 'check' && !(pinned && how !== 'unpins')) { up = null; pinned = false } }
  setTimeout(draw, 50)
  return {
    overlay: true,
    get front () { return front },
    heard (what, rest, at) {
      const on = name => places[name] && at(name)
      if (what === 'key') {
        if (rest === 'Shift+Space') { if (front) front = false; else leave() } else if (rest === 'Ctrl+D' && front) { front = false; up = 'check' } else if (rest === 'Alt+Shift+F') { front = false; up = FILTER } else if (rest === 'Escape') { if (menu) menu = null; else leave() } else if (rest === 'Enter') { up = up ?? null; menu = null }
      } else if (what === 'type') {
        if (menu === 'popup' && TOOL[rest]) { menu = null; up = TOOL[rest] } else if (up === FILTER) menu = 'found'
      } else if (what === 'click' || what === 'right') {
        const opens = Object.keys(OPENS[what]).find(on), box = Object.keys(places).some(on), was = menu
        if (opens) menu = OPENS[what][opens]
        else if (on('pin')) pinned = true
        else if (on('close') && what === 'click') { menu = null; if (up === 'check' && !pinned) leave(); else { up = null; pinned = false } } else if (!box && what === 'click') {
          if (front) { gets('click'); return }
          if (was && how !== 'stays') menu = null
          if (how === 'through' && was) gets('click')
          if (!was ? how !== 'never-leaves' : how === 'leaves' || how === 'filter-leaves' && was === 'found') leave()
        }
      } else return
      setImmediate(draw)
    },
    picture: () => [10, 10, 10]
  }
}
