// What the on-screen reads are tried on: each picture, the mouse, and the keys, with
// the tools' settings those keys need. For run.mjs here and tools/test/.
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const here = path.dirname(fileURLToPath(import.meta.url))
const ONCE = 'Ctrl + Alt + E', READ = 'Alt + Q', WATCH = 'Ctrl + Alt + Q', TREE = 'Alt + T'
// Name, picture, mouse, key, key again with the marks up, key that ends it.
export const SCENES = {
  poe1: [
    ...['17', '18', '20', '23', 'two'].map(n => [`essence-${n}`, `essence-real-${n}`, '1280,1300', ONCE, ONCE, '']),
    ['passive-out', 'passive-tree-real-zoomed-out', '1280,1300', TREE, '', TREE],
    ['atlas-out', 'atlas-tree-real-zoomed-out', '200,900', TREE, '', TREE],
    ['atlas-in', 'atlas-tree-real-zoomed-in', '200,900', TREE, '', TREE]
  ],
  poe2: [
    ['combos-1080p', 'runeshape-combos-1080p', '1400,900', READ, WATCH, WATCH],
    ['combos-1440p', 'runeshape-combos-1440p-orbs', '1900,1200', READ, WATCH, WATCH],
    ['rumours', 'runeshape-rumours', '1400,900', READ, WATCH, WATCH],
    ['map', 'runeshape-map-tooltip', '1010,250', READ, WATCH, WATCH],
    ['island', 'runeshape-island-panel-1440p', '684,961', READ, WATCH, WATCH]
  ]
}
const MADE = path.join(here, '../../goldens/over/trees')
const HIDDEN = { wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 5, y: 12 } }
export const TOOLS = {
  poe1: [
    { wmType: 'woke-essence-scan', hotkey: null, onceHotkey: ONCE, flagTypes: ['Misery', 'Envy', 'Dread', 'Scorn'], valueAlertChaos: 50, autoInMaps: false, iconWhenOff: true },
    { wmType: 'woke-pob-builds', buildsDir: MADE, pobExe: '', pinned: [], activeBuild: 'Showcase.xml', followChars: {}, treeHotkey: TREE },
    { wmType: 'woke-atlas-strategies', dataUrl: '', selectedId: 1, strategies: [{ id: 1, name: 'Breach threads', folder: '', league: '', tags: [], treeUrl: fs.readFileSync(path.join(MADE, 'atlas.txt'), 'utf8'), threads: [], scarabs: '', device: '', regex: '', notes: '' }] }
  ],
  poe2: [{ wmType: 'woke-runeshape-scan', hotkey: WATCH, scanHotkey: READ, keysQV: true, keysQ1: true, carryHotkey: 'Alt + G', resetHotkey: 'Ctrl + Alt + G', weights: {}, carried: [], glyphs: [], showPrices: true, showRumours: true, area: null }]
}
/** Puts the tools into settings, over what is there of them. */
export function put (config, tools) {
  for (const tool of tools) {
    const old = config.widgets.find(w => w.wmType === tool.wmType)
    if (old) Object.assign(old, { ...tool, wmWants: 'hide' })
    else config.widgets.push({ ...HIDDEN, ...tool, wmId: Math.max(0, ...config.widgets.map(w => w.wmId)) + 1 })
  }
}
