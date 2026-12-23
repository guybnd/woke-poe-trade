// Entry point for game-test.mjs: the built app as it ships (main.js), with a
// data folder of its own and no internet, plus a small local door the test asks
// what Electron itself thinks (which hotkeys are held, what the page shows).
const { app, BrowserWindow, globalShortcut } = require('electron')
const http = require('http')
const fs = require('fs')
const path = require('path')

// On Windows these come from the system, not from APPDATA. Before main.js reads them.
const data = process.env.WOKE_GAME_TEST_DATA
for (const name of ['appData', 'documents', 'crashDumps', 'logs']) {
  const dir = path.join(data, name)
  fs.mkdirSync(dir, { recursive: true })
  app.setPath(name, dir)
}
app.commandLine.appendSwitch('host-resolver-rules', 'MAP * ~NOTFOUND, EXCLUDE localhost, EXCLUDE 127.0.0.1')
require('./main.js')

const page = () => BrowserWindow.getAllWindows().find(w => w.webContents.getURL().includes('/index.html'))
const doors = {
  async state () {
    const w = page()
    return {
      userData: app.getPath('userData'),
      loaded: !!w && !w.webContents.isLoading() && await w.webContents.executeJavaScript("(document.querySelector('#app')?.childElementCount ?? 0) > 0"),
      visible: !!w?.isVisible(),
      focused: !!w?.isFocused()
    }
  },
  async registered ({ keys }) { return keys.map(k => globalShortcut.isRegistered(k)) },
  async shows ({ text }) {
    return await page().webContents.executeJavaScript(`[...document.querySelectorAll('body *')].some(e => e.childElementCount === 0 && e.textContent.includes(${JSON.stringify(text)}) && e.checkVisibility())`)
  },
  async quit () { setTimeout(() => app.quit(), 50); return true }
}
app.whenReady().then(() => {
  const server = http.createServer(async (req, res) => {
    let body = ''
    for await (const part of req) body += part
    try { res.end(JSON.stringify({ ok: await doors[req.url.slice(1)](JSON.parse(body || '{}')) })) } catch (e) { res.end(JSON.stringify({ error: String(e) })) }
  })
  server.listen(0, '127.0.0.1', () => fs.writeFileSync(path.join(data, 'door'), String(server.address().port)))
})
