// A made-up filter window for parts/loot-filter.mjs. `how` has it do one thing wrong.
export default ({ how, where, gets }) => {
  const window = { 'loot-filter': [20, 20, 600, 320], how: [500, 24, 20, 20], close: [590, 24, 20, 20] }
  const help = { 'filter-help': [30, 60, 580, 270], 'help-close': [540, 64, 40, 20] }
  let open = false, page = false
  const app = {
    front: true,
    heard (what, rest, at) {
      if (what === 'key' && rest === 'Alt+Shift+F') { open = true; app.front = false; if (how === 'key-leaks') gets('F') }
      // The top one takes the click.
      if (what === 'click' && open) {
        if (page && at('help-close')) page = how === 'stays'
        else if (at('how') && how !== 'dead') page = true
        else if (at('close')) open = page = false
      }
      where(open ? { ...window, ...(page ? help : {}) } : {})
    },
    picture: () => (page && how !== 'blank' ? [200, 180, 90] : open ? [60, 50, 40] : [10, 10, 10])
  }
  return app
}
