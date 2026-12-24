// Makes the build and the atlas strategy drawn on the trees: node make.mjs
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const here = path.dirname(fileURLToPath(import.meta.url))
const FIXTURES = path.join(here, '../../../../../testing/fixtures')
// `count` points out from `start`, along the tree's own links.
function walk (start, count, links) {
  const taken = new Set([start])
  for (const id of taken) for (const to of links(id)) if (taken.size <= count) taken.add(to)
  return [...taken].slice(1)
}
function atlasLink () {
  const { nodes } = JSON.parse(fs.readFileSync(path.join(FIXTURES, 'atlas-tree-export.json'), 'utf8'))
  const taken = walk(nodes.root.out[0], 100, id => [...(nodes[id].out ?? []), ...(nodes[id].in ?? [])].filter(x => x !== 'root' && nodes[x] && !nodes[x].isMastery))
  const bytes = Buffer.alloc(9 + taken.length * 2)
  bytes.writeUInt32BE(6, 0)
  bytes.writeUInt8(taken.length, 6)
  taken.forEach((id, i) => bytes.writeUInt16BE(Number(id), 7 + i * 2))
  return `https://www.pathofexile.com/fullscreen-atlas-skill-tree/${bytes.toString('base64url')}`
}
// The showcase build with a tree: out from the start at the bottom.
function builds () {
  const { nodes } = JSON.parse(fs.readFileSync(path.join(FIXTURES, '../../renderer/public/data/tree/passive-tree.json'), 'utf8'))
  const links = new Map()
  const real = new Set(nodes.filter(n => ['small', 'notable', 'key', 'jewel', 'start'].includes(n[3])).map(n => n[0]))
  for (const [id, , , , , , out] of nodes) {
    for (const to of out) if (real.has(id) && real.has(to)) for (const [a, b] of [[id, to], [to, id]]) links.set(`${a}`, [...(links.get(`${a}`) ?? []), `${b}`])
  }
  const xml = fs.readFileSync(path.join(FIXTURES, 'pob/Showcase.xml'), 'utf8')
  return xml.replace('<Spec title="Endgame">', `<Spec title="Endgame" classId="4" ascendClassId="0" nodes="${walk('50986', 160, id => links.get(id) ?? []).join(',')}">`)
}

fs.writeFileSync(path.join(here, 'Showcase.xml'), builds())
fs.writeFileSync(path.join(here, 'atlas.txt'), atlasLink())
