// Finds and loads the native addons kept in this folder: which file, for
// this system, wherever the app runs from. See README.md.
import fs from 'fs'
import path from 'path'
import { createRequire } from 'module'

// This folder, seen from each place the code can run:
const HOMES = [
  __dirname, // straight from source (tests)
  path.join(__dirname, 'native'), // the installed app: main.js at the root, native/ beside it
  path.join(__dirname, '../native') // main/dist/main.js in development
]

const FILES = {
  'clipboard-watch': 'clipboard-watch.node',
  'overlay-window': 'electron-overlay-window.node',
  uiohook: 'uiohook-napi.node'
}

export type AddonName = keyof typeof FILES

export function addonFile (name: AddonName): string {
  const system = `${process.platform}-${process.arch}`
  const inFolder = path.join(name, 'prebuilds', system, FILES[name])
  // In the installed app these paths point into app.asar. Electron's fs and
  // .node loader both know the file is unpacked beside it.
  const file = HOMES.map(home => path.join(home, inFolder)).find(f => fs.existsSync(f))
  if (!file) throw new Error(`No ${name} addon for ${system}: ${inFolder} not found around ${__dirname}`)
  return file
}

export function loadAddon<Addon> (name: AddonName): Addon {
  const file = addonFile(name)
  return createRequire(file)(file) as Addon
}
