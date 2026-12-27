// GGG's atlas tree export as the app ships it (renderer/public/spare-tree),
// for the specs that draw the tree. Fetched live, GitHub's 503s failed them.
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'
import type { Overlay } from './harness'

const EXPORT = 'https://raw.githubusercontent.com/grindinggear/atlastree-export/master/'
const SHIPPED = path.join(path.dirname(fileURLToPath(import.meta.url)), '../../renderer/public/spare-tree')

export interface AtlasNode { out?: string[], in?: string[], isMastery?: boolean }

export function atlasNodes<T = AtlasNode> (): Record<string, T> {
  return (JSON.parse(fs.readFileSync(path.join(SHIPPED, 'data.json'), 'utf8')) as { nodes: Record<string, T> }).nodes
}

// `gone`: the export doesn't answer at all.
export async function serveAtlasExport (overlay: Overlay, { gone = false } = {}) {
  await overlay.page.route(`${EXPORT}**`, async (route) => {
    if (gone) { await route.abort(); return }
    const file = path.join(SHIPPED, new URL(route.request().url()).pathname.split('/master/')[1])
    if (fs.existsSync(file)) await route.fulfill({ path: file, headers: { 'access-control-allow-origin': '*' } })
    else await route.fulfill({ status: 404 })
  })
}
