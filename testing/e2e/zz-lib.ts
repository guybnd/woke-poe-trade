export const dump = (page: any) => page.evaluate(() => {
  const out: any[] = []; const w = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT)
  while (w.nextNode()) { const n = w.currentNode as Text; const t = n.data.replace(/\s+/g, ' ').trim(); if (!t) continue
    const e = n.parentElement!; const cs = getComputedStyle(e); if (cs.visibility === 'hidden' || !(e as any).checkVisibility({ opacityProperty: true })) continue
    const r = document.createRange(); r.selectNodeContents(n); const b = r.getBoundingClientRect(); if (!b.width) continue
    out.push([t, [Math.round(b.x), Math.round(b.y), Math.round(b.width), Math.round(b.height)], cs.color, cs.fontSize, cs.fontFamily.split(',')[0]]) }
  return out })
