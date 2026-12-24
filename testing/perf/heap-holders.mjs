// What holds the memory of a page's scripts: the largest things in its heap,
// each with the way to it. For the tools' page of the native app.
//   node perf/heap-holders.mjs <file.heapsnapshot>
//   node perf/heap-holders.mjs [port=9333]     the running app's (see live-memory.mjs)
// least=<MB>: leaves out what holds less (0.4).
// Of a text it prints the first letters only when they are a data file's, never what it says.
import fs from 'node:fs'

const args = process.argv.slice(2)
const file = args.find(a => a.endsWith('.heapsnapshot'))
const least = Number(args.find(a => a.startsWith('least='))?.slice(6) ?? 0.4) * 1e6

const text = file ? fs.readFileSync(file, 'utf8') : await take(args.find(a => /^\d+$/.test(a)) ?? '9333')
const { snapshot: { meta }, nodes, edges, strings } = JSON.parse(text)
const N = meta.node_fields.length
const E = meta.edge_fields.length
const [TYPE, NAME, SIZE, EDGES] = ['type', 'name', 'self_size', 'edge_count'].map(f => meta.node_fields.indexOf(f))
const [KIND, KEY, TO] = ['type', 'name_or_index', 'to_node'].map(f => meta.edge_fields.indexOf(f))
const [nodeTypes, edgeTypes] = [meta.node_types[0], meta.edge_types[0]]
const WEAK = edgeTypes.indexOf('weak')
const count = nodes.length / N
const typeOf = v => nodeTypes[nodes[v * N + TYPE]]
const nameOf = v => strings[nodes[v * N + NAME]]

const first = new Uint32Array(count + 1)
for (let v = 0; v < count; v++) first[v + 1] = first[v] + nodes[v * N + EDGES]
const to = j => edges[j * E + TO] / N

// The order things are left in when all of it is walked from the root.
const order = new Uint32Array(count)
const place = new Int32Array(count).fill(-1)
{
  const at = first.slice(0, count)
  const seen = new Uint8Array(count)
  const way = [0]
  seen[0] = 1
  let done = 0
  while (way.length) {
    const v = way[way.length - 1]
    if (at[v] < first[v + 1]) {
      const j = at[v]++
      const w = to(j)
      if (edges[j * E + KIND] !== WEAK && !seen[w]) { seen[w] = 1; way.push(w) }
    } else { place[v] = done; order[done++] = v; way.pop() }
  }
  order.done = done
}
// Who points at whom.
const from = new Uint32Array(count + 1)
for (let v = 0; v < count; v++) if (place[v] >= 0) for (let j = first[v]; j < first[v + 1]; j++) if (edges[j * E + KIND] !== WEAK) from[to(j) + 1]++
for (let v = 0; v < count; v++) from[v + 1] += from[v]
const who = new Uint32Array(from[count])
{
  const next = from.slice(0, count)
  for (let v = 0; v < count; v++) if (place[v] >= 0) for (let j = first[v]; j < first[v + 1]; j++) if (edges[j * E + KIND] !== WEAK) who[next[to(j)]++] = v
}
// Holder: the one without which it would be gone (Cooper, Harvey, Kennedy).
const holder = new Int32Array(count).fill(-1)
holder[0] = 0
for (let changed = true; changed;) {
  changed = false
  for (let i = order.done - 2; i >= 0; i--) {
    const v = order[i]
    let best = -1
    for (let k = from[v]; k < from[v + 1]; k++) {
      let a = who[k]
      if (holder[a] === -1) continue
      if (best === -1) { best = a; continue }
      while (a !== best) {
        while (place[a] < place[best]) a = holder[a]
        while (place[best] < place[a]) best = holder[best]
      }
    }
    if (holder[v] !== best) { holder[v] = best; changed = true }
  }
}
const held = new Float64Array(count)
for (let v = 0; v < count; v++) held[v] = nodes[v * N + SIZE]
for (let i = 0; i < order.done - 1; i++) held[holder[order[i]]] += held[order[i]]

const kinds = new Map()
for (let v = 0; v < count; v++) kinds.set(typeOf(v), (kinds.get(typeOf(v)) ?? 0) + nodes[v * N + SIZE])
console.log(`${mb(held[0])} MB in all: ${[...kinds].sort((a, b) => b[1] - a[1]).slice(0, 8).map(([k, n]) => `${k} ${mb(n)}`).join(', ')}\n`)

const isText = v => /string$/.test(typeOf(v))
function called (v) {
  if (!isText(v)) return typeOf(v) === 'object' || typeOf(v) === 'native' || typeOf(v) === 'closure' ? nameOf(v).slice(0, 30) : ''
  return /^(\{"(ref|name|type|currencyOverviews|itemOverviews)":|const __vite)/.test(nameOf(v)) ? `text ${nameOf(v).slice(0, 28)}…` : 'text'
}
function key (p, v) {
  for (let j = first[p]; j < first[p + 1]; j++) {
    if (to(j) !== v || edges[j * E + KIND] === WEAK) continue
    const k = edges[j * E + KEY]
    const kind = edgeTypes[edges[j * E + KIND]]
    return kind === 'element' || kind === 'hidden' ? `[${k}]` : strings[k].slice(0, 30)
  }
  return '(more than one)'
}
function way (v) {
  const out = []
  for (; v !== 0 && out.length < 7; v = holder[v]) out.push(`${key(holder[v], v)}${called(v) ? `<${called(v)}>` : ''}`)
  return out.reverse().join(' . ')
}
/** What an object is, by its own fields. */
function fields (v) {
  const out = []
  for (let j = first[v]; j < first[v + 1] && out.length < 7; j++) {
    if (edgeTypes[edges[j * E + KIND]] === 'property' && strings[edges[j * E + KEY]] !== '__proto__') out.push(strings[edges[j * E + KEY]].slice(0, 20))
  }
  return out.length ? ` {${out.join(', ')}}` : ''
}
const below = new Map()
for (let i = 0; i < order.done - 1; i++) if (held[order[i]] >= least) below.set(holder[order[i]], (below.get(holder[order[i]]) ?? 0) + held[order[i]])
// One that is large only for one it holds says nothing of its own.
const rows = Array.from(order.subarray(0, order.done - 1)).filter(v => held[v] >= least && held[v] - (below.get(v) ?? 0) >= least / 2)
rows.sort((a, b) => held[b] - held[a])
for (const v of rows.slice(0, 80)) console.log(`${mb(held[v]).padStart(6)}  own ${mb(held[v] - (below.get(v) ?? 0)).padStart(5)}  ${way(v)}${fields(v)}`)
process.exit(0)

function mb (n) { return (n / 1e6).toFixed(1) }
async function take (port) {
  const { chromium } = await import('playwright')
  const browser = await chromium.connectOverCDP(`http://127.0.0.1:${port}`)
  const page = browser.contexts().flatMap(c => c.pages()).find(p => new URL(p.url()).pathname === '/index.html')
  const cdp = await page.context().newCDPSession(page)
  const parts = []
  cdp.on('HeapProfiler.addHeapSnapshotChunk', e => { parts.push(e.chunk) })
  await cdp.send('HeapProfiler.takeHeapSnapshot', { reportProgress: false })
  return parts.join('')
}
