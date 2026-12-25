// Entry point for game-test.mjs: the built app as it ships (main.js), with a
// data folder of its own and no internet, plus a small local door the test asks
// what Electron itself thinks (which hotkeys are held, what the page shows).
const { app, BrowserWindow, globalShortcut, screen } = require('electron')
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
      scale: screen.getPrimaryDisplay().scaleFactor,
      visible: !!w?.isVisible(),
      focused: !!w?.isFocused()
    }
  },
  async registered ({ keys }) { return keys.map(k => globalShortcut.isRegistered(k)) },
  // The price check is open and lists this line of the item.
  async shows ({ text }) {
    return await page().webContents.executeJavaScript(`(() => { const w = document.querySelector('#price-window'); if (!w?.checkVisibility()) return 'no price check'; const all = w.innerText.replace(/\\s+/g, ' '); return all.includes(${JSON.stringify(text)}) || all.slice(0, 600) })()`)
  },
  // The page saves its settings when it loses focus.
  async save () { await page().webContents.executeJavaScript("window.dispatchEvent(new Event('blur')); true"); return true },
  // Hands the page an item as a hotkey does, for where no key can be pressed.
  async copied ({ text }) {
    const { webContents } = page()
    webContents.debugger.attach()
    await webContents.debugger.sendCommand('Page.enable')
    await webContents.debugger.sendCommand('Page.addScriptToEvaluateOnNewDocument', { source: `{ const Real = WebSocket; window.WebSocket = class extends Real { constructor (...a) { super(...a); window.hostSocket = this } } }` })
    webContents.reload()
    await new Promise(resolve => webContents.once('did-finish-load', resolve))
    await new Promise(resolve => setTimeout(resolve, 3000))
    const event = { name: 'MAIN->CLIENT::item-text', payload: { target: 'price-check', clipboard: text, position: { x: 300, y: 300 }, focusOverlay: false } }
    await webContents.executeJavaScript(`window.hostSocket.dispatchEvent(new MessageEvent('message', { data: ${JSON.stringify(JSON.stringify(event))} })); true`)
    return true
  },
  // Asks Windows for the front, as the app does. Windows may say no.
  async askFront () { page().focus(); return true },
  // Asks to go back to the game, as closing a price check does. As a setup window's
  // line, so the app doesn't take it for the page its item checks go to.
  async backToGame () {
    return await page().webContents.executeJavaScript(`new Promise((resolve, reject) => {
      const s = new WebSocket('ws://' + location.host + '/events?role=setup')
      s.onerror = () => reject(new Error('no answer from the app'))
      s.onopen = () => { s.send(JSON.stringify({ name: 'OVERLAY->MAIN::focus-game' })); setTimeout(() => { s.close(); resolve(true) }, 100) }
    })`)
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
