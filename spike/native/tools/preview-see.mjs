// The preview that is open on another machine, in this one's browser: node tools/preview.mjs see [folder there]
// Its pictures come over ssh, and clicks and scrolls go back the same way. The page is for this computer alone:
// it listens on 127.0.0.1, and only its own address, which has a secret in it, is answered.
import http from 'node:http'
import fs from 'node:fs'
import path from 'node:path'
import { randomBytes } from 'node:crypto'
import { spawn } from 'node:child_process'

const PAGE = `<!doctype html><meta charset="utf-8"><title>Preview</title>
<style>body{margin:0;background:#1b1e22;color:#aab;font:13px system-ui}#s{padding:6px 10px}img{display:block;max-width:100vw;cursor:default}</style>
<div id="s">Waiting for the first picture</div><img id="p">
<script>
const p = document.getElementById('p'), s = document.getElementById('s'); let at = 0
const tell = () => { if (at) { const n = Math.round((Date.now() - at) / 1000); s.textContent = n < 2 ? 'Changed now' : 'Changed ' + (n < 90 ? n + ' s' : Math.round(n / 60) + ' min') + ' ago' } }
setInterval(tell, 1000)
const news = new EventSource('news')
news.onmessage = e => { p.src = 'picture?' + e.data; at = Date.now(); tell() }
news.onerror = () => { at = 0; s.textContent = 'Not connected' }
const go = (what, e, n = '') => { const b = p.getBoundingClientRect(), k = p.naturalWidth / b.width; fetch('do', { method: 'POST', body: [what, Math.round((e.clientX - b.left) * k), Math.round((e.clientY - b.top) * k), n].join(' ').trim() }) }
p.onclick = e => go('click', e)
p.oncontextmenu = e => { e.preventDefault(); go('right', e) }
let turned = 0, soon
p.addEventListener('wheel', e => { e.preventDefault(); turned -= e.deltaY / 100; clearTimeout(soon); soon = setTimeout(() => { const n = Math.round(turned) || Math.sign(turned); turned = 0; if (n) go('scroll', e, n) }, 80) }, { passive: false })
</script>`

// The one opened last in the devbox's workspaces, and whose it is.
const NEWEST = `f=$(ls -t ~/work/native-lane-*/spike/native/target/look/screen/Xvfb_screen0 2>/dev/null | head -1); [ -n "$f" ] || { echo 'No thread has a preview open there now.' >&2; exit 3; }; cd "\${f%/target/look/*}" && echo "Showing: $(git branch --show-current)" >&2`

/** `command`: runs a line of shell there. Resolves with the page's address; `ended` when the other side stops. */
export function see (command, folder, port = 0) {
  if (folder && !/^[\w~/.+-]+$/.test(folder)) throw new Error(`${folder}: not a folder's name`)
  const there = spawn(command[0], [...command.slice(1), `${folder ? `cd ${folder} && { [ ! -d spike/native ] || cd spike/native; }` : NEWEST} && exec bash look.sh follow`], { stdio: ['pipe', 'pipe', 'inherit'], windowsHide: true })
  const secret = randomBytes(12).toString('hex'), open = new Set()
  let left = Buffer.alloc(0), picture = null, count = 0
  there.stdin.on('error', () => {})
  there.stdout.on('data', d => {
    left = Buffer.concat([left, d])
    while (left.length >= 4 && left.length >= 4 + left.readUInt32BE(0)) {
      const n = left.readUInt32BE(0)
      picture = left.subarray(4, 4 + n); left = left.subarray(4 + n); count++
      for (const r of open) r.write(`data: ${count}\n\n`)
    }
  })
  const server = http.createServer((q, r) => {
    const own = `127.0.0.1:${server.address().port}`, [, key, what] = q.url.split('?')[0].split('/')
    // Another site in the same browser must not see the window or work it.
    if (q.headers.host !== own || key !== secret || (q.headers.origin && q.headers.origin !== `http://${own}`)) { r.writeHead(404).end(); return }
    if (what === '') { r.writeHead(200, { 'content-type': 'text/html' }).end(PAGE); return }
    if (what === 'picture' && picture) { r.writeHead(200, { 'content-type': 'image/png', 'cache-control': 'no-store' }).end(picture); return }
    if (what === 'news') { r.writeHead(200, { 'content-type': 'text/event-stream', 'cache-control': 'no-store' }); open.add(r); q.on('close', () => open.delete(r)); r.write(picture ? `data: ${count}\n\n` : ': \n\n'); return }
    if (what === 'do' && q.method === 'POST') {
      let said = ''
      q.on('data', d => { said = (said + d).slice(0, 100) }).on('end', () => { if (/^(click|right|scroll) \d+ \d+( -?\d+)?$/.test(said)) there.stdin.write(said + '\n'); r.writeHead(204).end() })
      return
    }
    r.writeHead(404).end()
  })
  const ended = new Promise(resolve => { there.on('error', e => { console.error(e.message); resolve(1) }).on('exit', code => resolve(code ?? 1)) }).then(code => { server.close(); server.closeAllConnections(); return code })
  return new Promise(resolve => server.listen(port, '127.0.0.1', () => resolve({ url: `http://127.0.0.1:${server.address().port}/${secret}/`, ended, close: () => there.stdin.end() })))
}
/** `WOKE_DEVBOX`, or the PC's own script for it: called with a line of shell, it runs that there. */
export const devbox = above => { const own = process.env.WOKE_DEVBOX ?? above('cache', 'dbx.sh'); return own && [bash(), path.resolve(own).replaceAll('\\', '/')] }
/** Git's own on Windows: PowerShell doesn't find it, or finds WSL's. */
const bash = () => [process.env.ProgramFiles, process.env.LOCALAPPDATA && path.join(process.env.LOCALAPPDATA, 'Programs')].map(d => d && path.join(d, 'Git/bin/bash.exe')).find(f => f && fs.existsSync(f)) ?? 'bash'
