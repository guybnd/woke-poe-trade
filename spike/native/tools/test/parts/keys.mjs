// The player's hotkeys and the overlay's windows: tools/drive/keys.mjs, which asks
// the page where its buttons are.
import fs from 'node:fs'
import path from 'node:path'
import { checked } from '../runner.mjs'

export default [{
  name: 'keys', start: 30000,
  open: async ctx => {
    const kept = ctx.folder(ctx.name), shots = path.join(kept, 'shots')
    fs.mkdirSync(shots)
    ctx.settings(kept, ctx.game)
    return ctx.start({
      run: 'keys', kept, program: process.execPath, app: ['--log', '--offline', '--title', `Woke window test ${ctx.game}`],
      args: app => [ctx.keys, String(ctx.game), ...app],
      env: {
        DRIVE_PRESS: ctx.tool('examples/press'), DRIVE_KEPT: kept, DRIVE_SHOTS: shots, DRIVE_ITEMS: path.join(ctx.repo, 'testing/fixtures', ctx.game === 1 ? 'items' : 'poe2'),
        DRIVE_SCREEN: `${ctx.screen.w} ${ctx.screen.h} ${ctx.screen.dpi}`
      }
    })
  },
  parts: [{
    id: 'overlay-keys', covers: [], limit: 150000,
    proves: { shows: 'Shift + Space, Escape, All tools, the Regex library opened, typed in and closed, a click beside everything, and that the game gets none of those keys.', not: "What F5, Ctrl + wheel, Ctrl + D and Alt + [ or ] gave the game is only written to the log. All tools is clicked at a fixed place, scaled from the laptop's screen." },
    run: async (s, finds) => {
      const code = await s.until(l => { if (l === null) return s.code; checked(l.replace(/^(PASS|FAIL) poe\d /, '$1 '), finds) })
      if (code !== 0 && finds.checks.every(c => c.ok)) finds.check(`it ended with ${code}, not at its end`, false)
      return 'it ran to its end'
    }
  }]
}]
