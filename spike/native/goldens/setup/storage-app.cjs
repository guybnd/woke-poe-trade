// Today's Electron with a page at the app's own address and no window to see:
// storage-app.cjs <page.js> <data folder>. Does what stdin's lines say.
const { app, BrowserWindow, protocol } = require('electron')
const fs = require('fs')
const readline = require('readline')
const [page, data] = process.argv.slice(-2)
app.setPath('userData', data)
let first = ''
app.whenReady().then(async () => {
  const html = () => new Response(`<!doctype html><meta charset=utf-8><script>${first}</script><script>${fs.readFileSync(page, 'utf8').replaceAll('</script', '<\\/script')}</script>`, { headers: { 'content-type': 'text/html' } })
  // Every address is made up here: nothing goes out.
  protocol.handle('http', html)
  protocol.handle('https', html)
  const w = new BrowserWindow({ show: false })
  const say = (v) => { process.stdout.write('>' + JSON.stringify(v ?? null) + '\n') }
  for await (const line of readline.createInterface({ input: process.stdin })) {
    const m = JSON.parse(line)
    if ('first' in m) first = m.first
    if (m.open) await w.loadURL(m.open)
    if (m.run) { say(await w.webContents.executeJavaScript(m.run)); continue }
    if (m.flush) { w.webContents.session.flushStorageData(); await new Promise(resolve => setTimeout(resolve, 300)) }
    say(null)
  }
  app.quit()
}).catch((e) => { console.error(e); app.exit(3) })
