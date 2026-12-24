// Today's build on the passive tree and its atlas strategy on the atlas tree,
// over the test screenshots, and what the native app is told to draw there.
import fs from 'fs'
import path from 'path'
import { test, expect, FIXTURES, tempDir } from './harness'
import type { Overlay } from './harness'

const out = process.env.WOKE_OVER_OUT!
const EXPORT = 'https://raw.githubusercontent.com/grindinggear/atlastree-export/master/'
test.describe.configure({ mode: 'parallel' })
test.setTimeout(150_000)

// `count` points out from `start`, along the tree's own links.
function walk (start: string, count: number, links: (id: string) => string[]): string[] {
  const taken = new Set([start])
  for (const id of taken) for (const to of links(id)) if (taken.size <= count) taken.add(to)
  return [...taken].slice(1)
}
function atlasLink (): string {
  const { nodes } = JSON.parse(fs.readFileSync(path.join(FIXTURES, 'atlas-tree-export.json'), 'utf8')) as { nodes: Record<string, { out?: string[], in?: string[], isMastery?: boolean }> }
  const taken = walk(nodes.root.out![0], 100, id => [...(nodes[id].out ?? []), ...(nodes[id].in ?? [])].filter(x => x !== 'root' && nodes[x] && !nodes[x].isMastery))
  const bytes = Buffer.alloc(9 + taken.length * 2)
  bytes.writeUInt32BE(6, 0)
  bytes.writeUInt8(taken.length, 6)
  taken.forEach((id, i) => bytes.writeUInt16BE(Number(id), 7 + i * 2))
  return `https://www.pathofexile.com/fullscreen-atlas-skill-tree/${bytes.toString('base64url')}`
}
// The showcase build with a tree: out from the start at the bottom.
function builds (): string {
  const { nodes } = JSON.parse(fs.readFileSync(path.join(FIXTURES, '../../renderer/public/data/tree/passive-tree.json'), 'utf8')) as { nodes: Array<[number, number, number, string, string, string[], number[]]> }
  const links = new Map<string, string[]>()
  const real = new Set(nodes.filter(n => ['small', 'notable', 'key', 'jewel', 'start'].includes(n[3])).map(n => n[0]))
  for (const [id, , , , , , out] of nodes) {
    for (const to of out) if (real.has(id) && real.has(to)) for (const [a, b] of [[id, to], [to, id]]) links.set(`${a}`, [...(links.get(`${a}`) ?? []), `${b}`])
  }
  const dir = tempDir('woke-trees-')
  const xml = fs.readFileSync(path.join(FIXTURES, 'pob/Showcase.xml'), 'utf8')
  fs.writeFileSync(path.join(dir, 'Showcase.xml'), xml.replace('<Spec title="Endgame">', `<Spec title="Endgame" classId="4" ascendClassId="0" nodes="${walk('50986', 160, id => links.get(id) ?? []).join(',')}">`))
  return dir
}

async function boot (overlay: Overlay, native: boolean) {
  if (native) await overlay.page.addInitScript(() => { (window as { wokeNative?: string[] }).wokeNative = ['menu', 'price-check', 'tree-marks'] })
  await overlay.page.route(`${EXPORT}**`, route => route.request().url().endsWith('data.json')
    ? route.fulfill({ contentType: 'application/json', body: fs.readFileSync(path.join(FIXTURES, 'atlas-tree-export.json')) })
    : route.abort())
  await overlay.boot({ widgets: [
    { wmType: 'woke-pob-builds', wmWants: 'hide', wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 5, y: 12 }, buildsDir: builds(), pobExe: '', pinned: [], activeBuild: 'Showcase.xml', followChars: {} },
    { wmType: 'woke-atlas-strategies', wmWants: 'hide', wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 5, y: 12 }, dataUrl: '', selectedId: 1, strategies: [{ id: 1, name: 'Breach threads', folder: '', league: '', tags: [], treeUrl: atlasLink(), threads: [], scarabs: '', device: '', regex: '', notes: '' }] }
  ] as never })
}
const SHOTS = ['passive-tree-real-zoomed-out', 'passive-tree-real-zoomed-in', 'atlas-tree-real-zoomed-out', 'atlas-tree-real-zoomed-in']

for (const native of [false, true]) {
  test(native ? 'told' : 'today', async ({ overlay, fakeApp }) => {
    fs.mkdirSync(out, { recursive: true })
    await overlay.page.setViewportSize({ width: 2560, height: 1440 })
    await boot(overlay, native)
    const told: Record<string, unknown> = {}
    for (const name of SHOTS) {
      await overlay.showScreen(`screens/${name}.png`)
      const layer = overlay.page.locator(name.startsWith('atlas') ? '[data-atlas-overlay]' : '[data-tree-overlay]')
      await overlay.pressHotkey('Alt + T')
      if (native) {
        const is = await fakeApp.waitForReceived('OVERLAY->MAIN::woke-dock', p => p.kind === 'tree-marks' && p.marks != null, 8_000) as { of: string }
        expect(is.of).toBe(name.startsWith('atlas') ? 'atlas' : 'build')
        told[name] = is
        await expect(layer).toHaveCount(0)
      } else {
        await expect(layer).toBeVisible({ timeout: 8_000 })
        await overlay.page.waitForTimeout(300)
        await overlay.page.screenshot({ path: path.join(out, `${name}.png`) })
      }
      await overlay.pressHotkey('Alt + T')
      if (native) await fakeApp.waitForReceived('OVERLAY->MAIN::woke-dock', p => p.kind === 'tree-marks' && p.marks == null)
      else await expect(layer).toBeHidden()
      fakeApp.clearReceived()
    }
    if (native) fs.writeFileSync(path.join(out, 'trees.json'), JSON.stringify(told))
  })
}
