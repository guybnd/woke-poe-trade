// Market map tile names with a word wider than the tile: cut to what fits plus
// "…" in code, not by CSS, so no text runs past its tile (the hover tooltip
// has the name whole). Measured off-screen from each name's data-full, so a
// name already cut is checked again as is. Its own chunk: loaded once the Map
// tab draws, not at startup.
export function fitNames (root: HTMLElement, prev: ReadonlyMap<string, string>): Map<string, string> {
  const probe = document.createElement('span')
  probe.style.cssText = 'position:absolute;left:0;top:0;visibility:hidden;white-space:nowrap'
  root.append(probe)
  const width = (text: string) => { probe.textContent = text; return probe.getBoundingClientRect().width }
  const next = new Map<string, string>()
  for (const el of root.querySelectorAll<HTMLElement>('[data-tile-name]')) {
    const key = el.dataset.key
    const full = el.dataset.full ?? ''
    const room = el.clientWidth - 1
    if (!key) continue
    // Hidden (no width yet): keep what was measured before.
    if (room <= 0) { const had = prev.get(key); if (had != null) next.set(key, had); continue }
    probe.className = el.className
    if (full.split(/\s+/).every(w => width(w) <= room)) continue
    let lo = 0
    let hi = full.length
    while (lo < hi) {
      const mid = Math.ceil((lo + hi) / 2)
      if (width(`${full.slice(0, mid).trimEnd()}…`) <= room) lo = mid
      else hi = mid - 1
    }
    next.set(key, lo ? `${full.slice(0, lo).trimEnd()}…` : '')
  }
  probe.remove()
  return next
}

export function sameNames (a: ReadonlyMap<string, string>, b: ReadonlyMap<string, string>): boolean {
  return a.size === b.size && [...a].every(([k, v]) => b.get(k) === v)
}
