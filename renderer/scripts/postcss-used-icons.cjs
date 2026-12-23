// woke: Font Awesome's style sheet names about 2,500 icons and we show some 300.
// The rest cost memory and style work in every window, so a build keeps only the
// icons whose name is written somewhere in our source: as `fa-name`, or as a
// quoted word ('gem') for names put together in code. Dev keeps them all, so a
// new icon shows without a restart. The whole sheet imported by itself
// (tab-bar/all-icons.ts) isn't touched.
const fs = require('fs')
const path = require('path')

const SOURCES = ['../src', '../../ipc', '../../main/src'].map(dir => path.join(__dirname, dir))
const ICON = /^\.fa-([a-z0-9-]+)$/

function namesIn (text) {
  return [...text.matchAll(/\bfa-([a-z0-9-]+)/g), ...text.matchAll(/(?<=['"`])([a-z0-9-]+)(?=['"`])/g)].map(m => m[1])
}

function namesInSource () {
  const names = new Set()
  const read = (dir) => {
    for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
      const file = path.join(dir, entry.name)
      if (entry.isDirectory()) read(file)
      else if (/\.(vue|ts|css|json)$/.test(entry.name)) for (const n of namesIn(fs.readFileSync(file, 'utf8'))) names.add(n)
    }
  }
  SOURCES.forEach(read)
  return names
}

let used
/** @param {{ all?: boolean, names?: Set<string> }} [opts] */
function plugin (opts = {}) {
  const all = opts.all ?? process.env.NODE_ENV !== 'production'
  return {
    postcssPlugin: 'woke-used-icons',
    Once (root) {
      if (all || /all\.min\.css$/.test(root.source?.input.file ?? '')) return
      root.walkRules(rule => {
        // An icon's own rule: only its names, and only the character it draws.
        if (!rule.nodes.length || !rule.nodes.every(d => d.prop === '--fa' || d.prop === '--fa--fa')) return
        const icons = rule.selectors.map(s => ICON.exec(s)?.[1])
        if (icons.some(n => !n)) return
        used ??= namesInSource()
        const names = opts.names ?? used
        const kept = icons.filter(n => names.has(n))
        if (!kept.length) rule.remove()
        else rule.selectors = kept.map(n => `.fa-${n}`)
      })
    }
  }
}
plugin.postcss = true
plugin.namesIn = namesIn
plugin.namesInSource = namesInSource

module.exports = plugin
