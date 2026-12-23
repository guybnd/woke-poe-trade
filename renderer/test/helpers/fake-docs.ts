// The app's saved documents (main/src/woke/data-files.ts docHandlers) for a
// store's test: `locked` is a file that's there but can't be read right now
// (doc-get answers null, doc-get-strict throws), `putFails` one that can't be
// written.
export function fakeDocs () {
  const docs = new Map<string, unknown>()
  const state = { locked: false, putFails: false }
  const puts: string[] = []
  const copy = <T>(v: T): T => v == null ? v : JSON.parse(JSON.stringify(v)) as T
  return {
    docs,
    puts,
    state,
    // Kept as `collection/key`.
    set: (id: string, value: unknown) => { docs.set(id, copy(value)) },
    get: <T = unknown>(id: string): T => docs.get(id) as T,
    reset () { docs.clear(); puts.length = 0; state.locked = false; state.putFails = false },
    request: async (op: string, args: { collection: string, key: string, value?: unknown }): Promise<unknown> => {
      const id = `${args.collection}/${args.key}`
      if (op === 'doc-get') return state.locked ? null : copy(docs.get(id) ?? null)
      if (op === 'doc-get-strict') {
        if (state.locked) throw new Error('EBUSY')
        return copy(docs.get(id) ?? null)
      }
      if (op === 'doc-put') {
        if (state.putFails) throw new Error('EPERM')
        puts.push(id)
        docs.set(id, copy(args.value))
        return true
      }
      return null
    }
  }
}
