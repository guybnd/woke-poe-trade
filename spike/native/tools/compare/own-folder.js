// Put before today's main.js in the compared copy only. The app pins its data
// folder to %APPDATA%\woke-poe-trade and writes filters under Documents: here
// both are inside the comparison's folder, and it won't start any other way.
(() => {
  const { app } = require('electron'), path = require('node:path'), fs = require('node:fs')
  const own = process.env.WOKE_USER_DATA
  if (!own) process.exit(3)
  const inside = p => path.resolve(p).toLowerCase().startsWith(path.resolve(own).toLowerCase() + path.sep)
  process.env.APPDATA = path.join(own, 'appdata')
  process.env.LOCALAPPDATA = path.join(own, 'local')
  for (const [name, dir] of [['appData', process.env.APPDATA], ['documents', path.join(own, 'documents')]]) { fs.mkdirSync(dir, { recursive: true }); app.setPath(name, dir) }
  const set = app.setPath.bind(app)
  app.setPath = (name, dir) => { if (!inside(dir)) process.exit(4); set(name, dir) }
  process.nextTick(() => { for (const name of ['appData', 'documents', 'userData', 'sessionData']) if (!inside(app.getPath(name))) process.exit(4) })
})();
