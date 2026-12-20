// The tree's points slider (pick atlstep B): a mark at each notable's point in
// the plan's order, keystones gold. `at` is the slider value that shows the
// passive taken (point 1 is the first taken); `frac` is where that sits on
// the slider, 0 to 1.
export interface PlanMark { at: number, frac: number, key: boolean, name: string }

export function planMarks (order: number[], nodeOf: (id: number) => { kind: string, name: string } | undefined): PlanMark[] {
  const n = order.length
  if (!n) return []
  const out: PlanMark[] = []
  order.forEach((id, i) => {
    const node = nodeOf(id)
    if (!node || (node.kind !== 'notable' && node.kind !== 'key')) return
    out.push({ at: i + 1, frac: (i + 1) / n, key: node.kind === 'key', name: node.name })
  })
  return out
}
