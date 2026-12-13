// The PoE 2 passive tree's art (node icons, frames, the medallion in the
// middle, the background), read from the game files by
// scripts/build-poe2-tree-art.mjs and shipped with the app in
// public/images/poe2-tree. Loaded the first time the PoE 2 tree opens; if it
// fails, the tree draws plain dots as before.
import type { Poe2TreeNode } from '@/assets/data/poe2/passive-tree'

export type Rect = [number, number, number, number]

export interface Poe2TreeArtFile {
  sheets: {
    icons: { url: string, coords: Record<string, Rect> }
    frames: { url: string, coords: Record<string, Rect> }
    background: { url: string }
  }
  // Tree units each frame covers.
  frames: Record<string, [number, number]>
  // Tree units an icon covers, by size.
  icons: Record<IconSize, number>
  // The picture in the middle of the tree, by ascendancy id ("Monk1") or
  // "class:" + class name ("class:Monk"): the game's round illustrations.
  middle?: Record<string, string>
}

export type IconSize = 'small' | 'notable' | 'keystone'

export interface Poe2TreeArt {
  file: Poe2TreeArtFile
  icons: CanvasImageSource
  // The icons as an unallocated node shows them: greyed and dim.
  iconsOff: CanvasImageSource
  frames: CanvasImageSource
  background: CanvasImageSource
}

// Mirrors iconSizeOf in build-poe2-tree-art.mjs.
export function iconSizeOf (n: Pick<Poe2TreeNode, 'kind' | 'icon'>): IconSize | null {
  if (!n.icon || n.kind === 'mastery' || n.kind === 'jewel' || n.kind === 'ascstart') return null
  if (n.kind === 'keystone') return 'keystone'
  if (n.kind === 'notable' || n.kind === 'start') return 'notable'
  return 'small'
}

// The frame a node draws in, on or off; null: none.
export function frameOf (n: Pick<Poe2TreeNode, 'kind' | 'asc' | 'anyAttribute' | 'attributes'>, on: boolean): string | null {
  const s = on ? 'On' : 'Off'
  if (n.kind === 'ascstart') return 'ascStart'
  if (n.kind === 'jewel') return `jewel${s}`
  if (n.asc) return n.kind === 'small' ? `ascSmall${s}` : `ascLarge${s}`
  switch (n.kind) {
    case 'small': return n.anyAttribute ? `plus${s}` : `small${s}`
    case 'notable': case 'start': return `notable${s}`
    case 'keystone': return `keystone${s}`
    default: return null
  }
}

function image (url: string): Promise<HTMLImageElement> {
  return new Promise((resolve, reject) => {
    const img = new Image()
    img.onload = () => resolve(img)
    img.onerror = () => reject(new Error(`${url} didn't load`))
    img.src = url
  })
}

// The unallocated look, made once from the icons.
function dimmed (img: HTMLImageElement): CanvasImageSource {
  const c = document.createElement('canvas')
  c.width = img.naturalWidth
  c.height = img.naturalHeight
  const g = c.getContext('2d')
  if (!g) return img
  g.filter = 'grayscale(0.7) brightness(0.55)'
  g.drawImage(img, 0, 0)
  return c
}

// The middle picture's key for a build: its ascendancy's, else its class's.
export function middleKey (asc: string | null | undefined, className: string | null | undefined): string {
  return asc || `class:${className ?? ''}`
}

// Middle pictures are about 2.4 MB each once decoded: only the last few
// stay loaded (most recently used last in the map).
export const MIDDLES_KEPT = 3
const middles = new Map<string, Promise<HTMLImageElement>>()

// One middle picture, loaded when a build that shows it opens.
export function loadMiddleArt (url: string): Promise<HTMLImageElement> {
  let p = middles.get(url)
  if (p) {
    middles.delete(url)
  } else {
    p = image(import.meta.env.BASE_URL + url)
    const mine = p
    p.catch(() => { if (middles.get(url) === mine) middles.delete(url) })
  }
  middles.set(url, p)
  while (middles.size > MIDDLES_KEPT) middles.delete(middles.keys().next().value!)
  return p
}

let loading: Promise<Poe2TreeArt> | null = null

export function loadPoe2TreeArt (): Promise<Poe2TreeArt> {
  if (!loading) {
    const base = import.meta.env.BASE_URL
    loading = fetch(`${base}images/poe2-tree/art.json`)
      .then(r => {
        if (!r.ok) throw new Error(`art.json: HTTP ${r.status}`)
        return r.json() as Promise<Poe2TreeArtFile>
      })
      .then(async file => {
        const [icons, frames, background] = await Promise.all([
          image(base + file.sheets.icons.url),
          image(base + file.sheets.frames.url),
          image(base + file.sheets.background.url)
        ])
        return { file, icons, iconsOff: dimmed(icons), frames, background }
      })
      .catch(e => { loading = null; throw e })
  }
  return loading
}
