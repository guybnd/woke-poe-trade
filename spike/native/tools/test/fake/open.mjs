// An app that starts as a player's own but for --test, with parts that start it so (runner.test.mjs).
// `how`: what goes wrong. The lines that begin with ## are what guard.exe says.
import fs from 'node:fs'
import path from 'node:path'
import { part, start } from '../player.mjs'

const old = user => path.join(user, 'AppData/Roaming/woke-poe-trade')
const area = (run, more = {}) => ({
  name: `as-${run}`, page: true, games: [1],
  open: start(() => ({ run, saved: true, page: false, before: (kept, user) => { fs.mkdirSync(old(user), { recursive: true }); fs.writeFileSync(path.join(old(user), 'config.json'), '{}') }, ...more })),
  parts: [part(`${run}-opens`, 20, 'It starts.', '', async (p, finds, ctx, s) => {
    if (process.env.FAKE_HOW === 'crash' || process.env.FAKE_HOW === 'alone') await p.crash()
    const two = await ctx.again()
    finds.check('it has what was put there', fs.existsSync(path.join(old(s.user), 'config.json')) && await two.front())
  }, { covers: [] })]
})
export default [area('import'), area('desktop'), area('filter-in-game', { title: 'Woke filter 1' })]
  .concat([{ name: 'after', page: true, games: [1], open: start(() => ({ run: 'tools', title: 'Woke after 1', page: false })), parts: [part('after-it', 20, 'One that needs none of it.', '', async (p, finds) => { finds.check('it runs', await p.front()) }, { covers: [] })] }])
export const app = ({ how }) => {
  console.log('## app 1 woke-app.exe --test')
  return {
    front: true,
    heard (what) {
      if (what !== 'crash') return
      if (how === 'crash') { fs.writeFileSync(process.env.FAKE_TOUCH, 'x'); console.log('## app 2 woke-app.exe --test --watched') }
      if (how === 'alone') { console.log('## stopped: a process of the app was started without --test: woke-app.exe'); setTimeout(() => process.exit(4), 50) }
      return 'true'
    }
  }
}
