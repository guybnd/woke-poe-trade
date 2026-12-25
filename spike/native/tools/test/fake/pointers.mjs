// A made-up toolbar and Regex library that say which pointer the mouse has, for parts/pointers.mjs.
// `how` has it do one thing wrong.
const inside = ([x, y], b) => !!b && x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3]
const [X, Y, W, H] = [100, 100, 352, 600], /** The made-up display is at 150 %. */ SIDE = 48

export default ({ how, where }) => {
  let mouse = [5, 5], front = true, open = false, all = false, areas = {}
  function draw () {
    const icon = [300, 320, 34, 34], card = [260, 200, 200, 100], dock = { 'icon loot-filter': icon }
    areas = {}
    if (front && (inside(mouse, icon) || inside(mouse, card))) { dock['card loot-filter'] = card; areas['level-2'] = [300, 240, 20, 20] }
    if (!front) { areas.grip = [500, 330, 12, 20]; areas['all-tools'] = [10, 200, 40, 40]; if (all) areas.popup = [60, 200, 30, 30] }
    if (!front && open) Object.assign(areas, { 'woke-regex-library': [X, Y, W, H], title: [X, Y, W, 24], close: [X + 328, Y + 2, 20, 20], filter: [X + 6, Y + 30, 240, 26], generate: [X + 6, Y + 200, 200, 26] })
    where(dock, {}, 'dock'); where(areas)
  }
  const on = n => inside(mouse, areas[n])
  function pointer () {
    const s = how === 'too-small' ? 32 : SIDE
    if (how === 'windows') return on('close') ? 'windows hand' : 'windows arrow'
    if (front && !on('level-2') && !inside(mouse, [300, 320, 34, 34])) return 'windows arrow'
    if (on('filter')) return 'windows text'
    if (on('level-2')) return how === 'dark-in-play' ? `dark ${s}` : `gold ${s}`
    if (on('grip')) return `a hand ${s}`
    if (open && mouse[0] > X + W - 14 && mouse[1] > Y + H - 14 && inside(mouse, [X, Y, W, H])) return 'windows corner'
    if (open && inside(mouse, [X + W - 6, Y + 14, 6, H])) return `across ${s}`
    if (open && inside(mouse, [X, Y + H - 6, W, 6])) return `down ${s}`
    return on('close') || on('generate') || on('all-tools') ? `gold ${s}` : `dark ${s}`
  }
  const app = {
    overlay: true, front: true,
    // The whole picture is of one colour: gold while the mouse is on the button.
    picture: () => (on('generate') && how !== 'no-line' ? [180, 160, 110] : [30, 26, 20]),
    heard (what, rest) {
      if (['move', 'click'].includes(what)) mouse = rest.split(' ').map(Number)
      if (what === 'click') { if (on('close')) open = false; else if (on('all-tools')) all = true }
      if (what === 'key' && rest === 'Shift+Space') { front = app.front = !front; all = false }
      if (what === 'key' && rest === 'Enter' && all) { all = false; open = true }
      draw()
      return what === 'pointer' ? pointer() : undefined
    }
  }
  setTimeout(draw, 50)
  return app
}
