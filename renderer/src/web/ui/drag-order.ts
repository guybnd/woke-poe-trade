// The numbers behind a list whose rows are dragged into another order.
export interface Span { start: number, end: number }

/** Where the row lifted from `from` lands, moved by `by`: it passes a
 *  neighbour once its own edge is over that neighbour's middle. */
export function landingAt (rows: readonly Span[], from: number, by: number): number {
  const start = rows[from].start + by
  const end = rows[from].end + by
  const middle = (i: number) => (rows[i].start + rows[i].end) / 2
  let to = from
  if (by > 0) while (to < rows.length - 1 && end > middle(to + 1)) to++
  else while (to > 0 && start < middle(to - 1)) to--
  return to
}

/** How far each row moves aside while the one from `from` is over `to`. */
export function makeRoom (rows: readonly Span[], from: number, to: number): number[] {
  // What the lifted row takes up, with the space between it and the next one.
  const next = from < rows.length - 1 ? rows[from + 1].start - rows[from].start : 0
  const prev = from > 0 ? rows[from].end - rows[from - 1].end : 0
  return rows.map((_, i) => {
    if (i > from && i <= to) return -next
    if (i < from && i >= to) return prev
    return 0
  })
}

/** `list` with the item at `from` moved to `to`. */
export function moved<T> (list: readonly T[], from: number, to: number): T[] {
  const out = [...list]
  out.splice(to, 0, ...out.splice(from, 1))
  return out
}
