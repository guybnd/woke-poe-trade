// Runs `then` once `font` (a canvas font string) has loaded, and not at all
// when it already has: whoever asks has then measured with the real font.
// document.fonts.ready is only touched while a font is missing, since reading
// it makes the browser lay out the page there and then.
export function onceFontIn (font: string, then: () => void): void {
  if (typeof document === 'undefined' || !document.fonts) return
  try { if (document.fonts.check(font)) return } catch {}
  document.fonts.ready.then(then).catch(() => {})
}
