// One saved document (woke-docs/<collection>/<key>.json) held in memory, for
// any tool that reads it, changes it and writes it back. What every such store
// has to get right is here once:
// - A file that can't be read right now (antivirus or a sync tool has it) is
//   not an empty one. Nothing is written until it has been read; a change made
//   before that shows at once and goes on top of the file's when it reads.
// - A failed read or write is tried again a minute later, and at the next change.
// - A change always lands in the document it was made for: a league or game
//   switched meanwhile never gets it, nor shows it.
// Writes go out in the order they were made (main writes them one by one).
import { shallowRef } from 'vue'
import type { ShallowRef } from 'vue'
import { hostRequest } from './host'

export const DOC_RETRY_MS = 60_000

export interface DocStoreOptions<T> {
  // Asked each time, so it follows the game: gameCollection, netWorthDocs.
  collection: () => string
  // Left out when there are several (one per league): load(key) picks one.
  key?: string
  // The file's contents, checked. Never called with null.
  parse: (raw: unknown, key: string) => T
  // No file yet, or not read yet.
  empty: () => T
  // Where an older version kept it, read when there's no file (null: nothing there).
  old?: (key: string) => Promise<unknown>
  // Another page of the app may write the same file: read again before each
  // change, unless an earlier one still has to be saved.
  fresh?: boolean
  // Each time a changed document is sent to its file, a retry too. `saved`: whether it got there.
  onWrite?: (doc: T, key: string, saved: Promise<boolean>) => void
}

export interface DocStore<T> {
  // The document load() picked last. Before it's read: `empty`, and what was changed since.
  value: ShallowRef<T>
  // True once it has been read (or there's no file yet).
  ready: ShallowRef<boolean>
  // Why it couldn't be read; '' when it could.
  error: ShallowRef<string>
  // True once it's in, false when it can't be read right now.
  load: (key?: string) => Promise<boolean>
  // `fn` is given the document and returns the changed one (the same one: no
  // write). It may run twice: on what's shown, then on what the file holds.
  // True once it's in the file; false when it isn't yet (it's kept, and tried again).
  update: (fn: (doc: T) => T, key?: string) => Promise<boolean>
  // Sends what a failed write left behind, and waits for the writes under way.
  flush: () => Promise<void>
}

interface Slot<T> {
  collection: string
  key: string
  doc: T
  read: boolean
  error: string
  reading: Promise<boolean> | null
  // Changes made before the file was read.
  waiting: Array<(doc: T) => T>
  // Counts changes: `saved` is the newest one in the file.
  changes: number
  saved: number
  writing: Set<Promise<boolean>>
  retry?: ReturnType<typeof setTimeout>
}

export function docStore<T> (opts: DocStoreOptions<T>): DocStore<T> {
  const value = shallowRef(opts.empty()) as ShallowRef<T>
  const ready = shallowRef(false)
  const error = shallowRef('')
  const slots = new Map<string, Slot<T>>()
  let shown: Slot<T> | null = null

  function slotFor (key: string): Slot<T> {
    const collection = opts.collection()
    const id = `${collection}/${key}`
    let s = slots.get(id)
    if (!s) {
      s = { collection, key, doc: opts.empty(), read: false, error: '', reading: null, waiting: [], changes: 0, saved: 0, writing: new Set() }
      slots.set(id, s)
    }
    return s
  }

  function show (s: Slot<T>) {
    if (s !== shown) return
    value.value = s.doc
    ready.value = s.read
    error.value = s.error
  }

  function pick (key: string): Slot<T> {
    const s = slotFor(key)
    if (s === shown) return s
    shown = s
    // The others go once they have nothing left to save (read again if picked again).
    for (const [id, o] of slots) {
      if (o === s || o.waiting.length || o.writing.size || o.saved < o.changes) continue
      clearTimeout(o.retry)
      slots.delete(id)
    }
    show(s)
    return s
  }

  function retryLater (s: Slot<T>) {
    clearTimeout(s.retry)
    s.retry = setTimeout(() => {
      if (!s.read) read(s).catch(() => {})
      else if (s.saved < s.changes) write(s).catch(() => {})
    }, DOC_RETRY_MS)
  }

  function change (s: Slot<T>, next: T) {
    if (next === s.doc) return
    s.doc = next
    s.changes++
  }

  async function readFile (s: Slot<T>): Promise<boolean> {
    let file: T
    try {
      // Strict: null only when there's no file yet; a locked one throws.
      const raw = await hostRequest('doc-get-strict', { collection: s.collection, key: s.key }) as unknown ?? await opts.old?.(s.key)
      file = raw == null ? opts.empty() : opts.parse(raw, s.key)
    } catch (e) {
      s.error = e instanceof Error ? e.message : String(e)
      show(s)
      if (s === shown || s.waiting.length) retryLater(s)
      return false
    }
    clearTimeout(s.retry)
    s.read = true
    s.error = ''
    s.doc = file
    const waiting = s.waiting
    s.waiting = []
    for (const fn of waiting) change(s, fn(s.doc))
    show(s)
    if (s.saved < s.changes) write(s).catch(() => {})
    return true
  }
  function read (s: Slot<T>): Promise<boolean> {
    if (s.read) return Promise.resolve(true)
    s.reading ??= readFile(s).finally(() => { s.reading = null })
    return s.reading
  }

  function write (s: Slot<T>): Promise<boolean> {
    const n = s.changes
    const p: Promise<boolean> = hostRequest('doc-put', { collection: s.collection, key: s.key, value: s.doc })
      .then(() => { s.saved = Math.max(s.saved, n); return true }, () => { retryLater(s); return false })
      .finally(() => { s.writing.delete(p) })
    s.writing.add(p)
    opts.onWrite?.(s.doc, s.key, p)
    // One that failed is in the file all the same when a later one got there.
    return p.then(async ok => ok || await settled(s, n))
  }

  async function settled (s: Slot<T>, change = s.changes): Promise<boolean> {
    await Promise.all(s.writing)
    return s.saved >= change
  }

  function keyOf (key: string | undefined): string {
    const k = key ?? opts.key ?? shown?.key
    if (k == null) throw new Error('No document picked')
    return k
  }

  return {
    value,
    ready,
    error,
    load: async (key) => await read(pick(keyOf(key))),
    async update (fn, key) {
      const k = keyOf(key)
      // Another league's than the one shown: changed on its own, not shown.
      const s = !shown || shown.key === k ? pick(k) : slotFor(k)
      if (opts.fresh && s.saved >= s.changes) s.read = false
      if (!s.read) {
        s.doc = fn(s.doc)
        s.waiting.push(fn)
        show(s)
        return await read(s) && await settled(s)
      }
      const before = s.changes
      change(s, fn(s.doc))
      show(s)
      return await (s.changes === before ? settled(s) : write(s))
    },
    async flush () {
      const all = [...slots.values()]
      for (const s of all) if (s.read && !s.writing.size && s.saved < s.changes) write(s).catch(() => {})
      await Promise.all(all.map(s => settled(s)))
    }
  }
}
