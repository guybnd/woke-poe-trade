// The loot filter: its window, its item card and its keys. The files it saves go to
// the made-up user's game folder of this start, never to the player's.
import fs from 'node:fs'
import path from 'node:path'
import { part, start } from '../player.mjs'
import { grown } from '../png.mjs'
import { sleep } from '../session.mjs'

const EDITOR = 'Alt+Shift+F'
/** A player's filter tool, with its usual keys. */
export const withFilter = c => c.widgets.push({
  wmId: 90, wmType: 'woke-loot-filter', wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 10, y: 12 },
  sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F', reloadHotkey: null, stricterHotkey: 'Alt + BracketRight', looserHotkey: 'Alt + BracketLeft',
  reloadViaChat: true, reloadWhenSafe: true, folder: ''
})
/** Where the game of this start keeps its filters: the app finds it there by itself. */
export const gameFolder = (kept, game) => path.join(kept, 'user/Documents/My Games', game === 2 ? 'Path of Exile 2' : 'Path of Exile')

export default [{
  name: 'filter-window', page: true, start: 60000,
  open: start(({ game }) => ({
    run: 'filter', title: `Woke filter ${game}`, page: false, saved: true, change: withFilter,
    before: kept => fs.mkdirSync(gameFolder(kept, game), { recursive: true })
  })),
  parts: [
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
    }, { covers: [] })
  ]
}]
