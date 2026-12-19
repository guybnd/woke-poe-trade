// Past runs split for the list (pick R4): finished runs first, in their own
// order, then the runs quit early, which fold away under their own heading.
// With no finished run yet, the quit runs are the whole list: no fold.
export function historyGroups<T> (runs: readonly T[], complete: (r: T) => boolean): Array<{ key: 'done' | 'quit', runs: T[] }> {
  const done = runs.filter(complete)
  const quit = runs.filter(r => !complete(r))
  if (!done.length) return quit.length ? [{ key: 'done', runs: quit }] : []
  return [
    ...(done.length ? [{ key: 'done' as const, runs: done }] : []),
    ...(quit.length ? [{ key: 'quit' as const, runs: quit }] : [])
  ]
}
