// woke: one game-style cursor across the overlay (WOKEPOET-1039).
//
// Every `cursor: pointer` / `default` in our CSS (Tailwind's preflight and
// `cursor-pointer` included) becomes `var(--w-cur…, <the same keyword>)`, and the
// resize ones get the game's arrows. theme.css sets the variables only outside
// the classic theme, so classic keeps the plain keywords.
//
// A selector list can't do this: a clickable <div> with its own `cursor: pointer`
// isn't a button, so it showed Windows' hand next to our arrow on its text.

const MAP = {
  'pointer': '--w-cur-hand',
  'default': '--w-cur',
  'ew-resize': '--w-cur-ew',
  'col-resize': '--w-cur-ew',
  'ns-resize': '--w-cur-ns',
  'row-resize': '--w-cur-ns'
}

function gameCursor (value) {
  const m = /^\s*([a-z-]+)\s*(!important)?\s*$/.exec(value)
  if (!m || !(m[1] in MAP)) return null
  return `var(${MAP[m[1]]}, ${m[1]})${m[2] ? ' !important' : ''}`
}

function plugin () {
  return {
    postcssPlugin: 'woke-game-cursor',
    Declaration: {
      cursor (decl) {
        const next = gameCursor(decl.value)
        if (next) decl.value = next
      }
    }
  }
}
plugin.postcss = true
plugin.gameCursor = gameCursor

module.exports = plugin
