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
  // And its own port: the player's copy keeps 8585, whichever starts first.
  const net = require('node:net'), listen = net.Server.prototype.listen, port = Number(process.env.WOKE_TEST_PORT || 18585)
  net.Server.prototype.listen = function (o, ...rest) { return listen.call(this, o && typeof o === 'object' && Number(o.port) === 8585 ? { ...o, port } : o, ...rest) }
  const set = app.setPath.bind(app)
  app.setPath = (name, dir) => { if (!inside(dir)) process.exit(4); set(name, dir) }
  // A first start only saves its settings when it quits by itself.
  const quit = Number(process.env.WOKE_QUIT_AFTER)
  if (quit) setTimeout(() => app.quit(), quit)
  process.nextTick(() => { for (const name of ['appData', 'documents', 'userData', 'sessionData']) if (!inside(app.getPath(name))) process.exit(4) })
})();
