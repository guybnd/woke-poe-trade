// A line image's text, for every scan: read once, then remembered. A panel
// still on screen, or opened again, gives the very same line images, and
// comparing them costs next to nothing. The text reader itself is ocrLine.
import { ocrLine } from './map-scan-vision'
import type { LineImage } from './map-scan-vision'

// A few panels' worth; a line is about 30 KB.
const KEPT = 64
const known = new Map<string, string>()

export function readLine (img: LineImage): string {
  const { buffer, byteOffset, byteLength } = img.data
  const key = `${img.width}:${Buffer.from(buffer, byteOffset, byteLength).toString('latin1')}`
  const text = known.get(key) ?? ocrLine(img)
  // Newest last: the oldest goes first.
  known.delete(key)
  known.set(key, text)
  if (known.size > KEPT) known.delete(known.keys().next().value!)
  return text
}
