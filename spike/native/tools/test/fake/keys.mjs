// Stands in for tools/drive/keys.mjs.
import { spawn } from 'node:child_process'
const [game, app, ...args] = process.argv.slice(2)
const p = spawn(app, args, { stdio: ['ignore', 'pipe', 'inherit'] })
await new Promise(resolve => p.stdout.once('data', resolve))
console.log(`PASS poe${game} Shift + Space opens the overlay `)
console.log(`     F5 gave the game: Enter`)
if (process.env.FAKE_KEYS === 'throws') throw new Error('no page')
console.log(`PASS poe${game} its box takes typing `)
p.kill(); process.exit(0)
