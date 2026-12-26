// What cargo.mjs lets `cargo run` start in the program's place: notes how cargo would have started it.
import fs from 'node:fs'

const [to, command, ...args] = process.argv.slice(2)
fs.writeFileSync(to, JSON.stringify({ command, args, cwd: process.cwd(), env: process.env }))
