/** A picture as Windows and Electron hand it over: 4 bytes a pixel, blue first (BGRA). */
export interface ImageData {
  width: number
  height: number
  data: Uint8Array
}

/** A colour as a colour picker shows it (degrees, percent, percent), in OpenCV's bytes. */
export function hsvToU8 (h: number, s: number, v: number): number[] {
  const toByte = (value: number, full: number) => Math.round(value * 255 / full)
  return [toByte(h, 360), toByte(s, 100), toByte(v, 100)]
}

/** How long `fn` took, in ms. */
export function timeIt (fn: () => void): number {
  const before = performance.now()
  fn()
  return performance.now() - before
}
