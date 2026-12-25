// A small site on this PC in place of the internet's, all of one colour, that
// tells the runner which keys it got.
import http from 'node:http'

export const PINK = (r, g, b) => r > 180 && g < 40 && b > 180
export const PAGE = `<!doctype html><title>Woke test site</title><style>html,body{margin:0;height:100%;background:#c800c8}input{position:fixed;left:40px;bottom:40px;width:200px}</style><input>
<script>
const say = what => fetch('/said?' + encodeURIComponent(what))
addEventListener('keydown', e => say('key ' + (e.ctrlKey ? 'Ctrl+' : '') + (e.shiftKey ? 'Shift+' : '') + e.code), true)
addEventListener('pointerdown', () => say('click'), true)
if (location.hash === '#sound') { const c = new AudioContext(), o = c.createOscillator(), g = c.createGain(); g.gain.value = 0.05; o.connect(g).connect(c.destination); o.start(); setInterval(() => say('sound ' + c.state), 500) }
say('up')
</script>`
export async function site () {
  const said = []
  const server = http.createServer((q, a) => {
    if (q.url.startsWith('/said?')) { said.push(decodeURIComponent(q.url.slice(6))); a.writeHead(204); return a.end() }
    a.writeHead(q.url === '/' ? 200 : 404, { 'content-type': 'text/html' })
    a.end(q.url === '/' ? PAGE : '')
  })
  await new Promise((resolve, reject) => { server.on('error', reject); server.listen(0, '127.0.0.1', resolve) })
  return { url: `http://127.0.0.1:${server.address().port}/`, said, shut: () => { server.closeAllConnections(); server.close() } }
}
