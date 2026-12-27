// GitHub's part of a rollout on this PC alone, for trying rollout.mjs with real updaters:
//   stand-in.mjs new <folder> <today.json|move.json> <folder with today's setup and its latest.yml>
//   stand-in.mjs serve <folder> [<port>]
// The addresses are those of packaging/today.json.
import fs from 'node:fs'
import http from 'node:http'
import path from 'node:path'
const [what, at, x, from] = process.argv.slice(2)
if (what === 'new') {
  const over = JSON.parse(fs.readFileSync(x)).over, dir = path.join(at, 'releases', `v${over.newest}`), setup = over.setup.replace('{version}', over.newest)
  fs.mkdirSync(dir, { recursive: true }); fs.copyFileSync(x, path.join(at, 'who.json'))
  for (const f of [setup, 'latest.yml']) fs.copyFileSync(path.join(from, f), path.join(dir, f))
  fs.writeFileSync(path.join(at, 'state.json'), JSON.stringify({ latest: over.newest, pre: [] }))
} else if (what === 'serve') {
  http.createServer((q, r) => {
    const p = new URL(q.url, 'http://x').pathname, state = JSON.parse(fs.readFileSync(path.join(at, 'state.json')))
    const m = /^\/(?:native\/([\d.]+)|download\/v([\d.]+))\/([\w.-]+)$/.exec(p)
    const file = p === '/native/native.json' ? 'native.json' : m ? `releases/v${m[1] ?? m[2]}/${m[3]}` : /^\/[\w.-]+$/.test(p) ? `releases/v${state.latest}${p}` : 'none'
    let body = Buffer.from('no'), code = 404
    try { body = fs.readFileSync(path.join(at, file)); code = 200 } catch {}
    fs.appendFileSync(path.join(at, 'asked.txt'), `${p} ${code}\n`)
    const part = code === 200 && /^bytes=(\d+)-(\d*)$/.exec(q.headers.range ?? ''), all = body.length
    if (part) { const a = +part[1], z = part[2] ? Math.min(+part[2], all - 1) : all - 1; r.setHeader('content-range', `bytes ${a}-${z}/${all}`); body = body.subarray(a, z + 1); code = 206 }
    r.writeHead(code, { 'content-length': body.length, 'accept-ranges': 'bytes' }); r.end(body)
  }).listen(Number(x ?? 8799), '127.0.0.1')
} else { console.error('stand-in.mjs new|serve <folder> …'); process.exit(2) }
