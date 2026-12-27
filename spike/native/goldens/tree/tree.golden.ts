// Random clicks, drags, keys and names on today's saved list, set up as each
// of the four tools sets it up, with all that's saved after every one. And
// names in the order today's app sorts them.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { nextTick } from 'vue'
import { useSavedTree } from '@/web/woke/shared/use-saved-tree'
import { cleanPath, isUnder, movedPath } from '@/web/woke/shared/saved-tree'
import { removeEntries } from '@/web/woke/shared/saved-list'
import { matchesQuery, nextId } from '@/web/woke/shared/library'

let seed = 23
const rnd = () => {
  seed = (seed + 0x6D2B79F5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const one = <T>(list: readonly T[]): T => list[Math.floor(rnd() * list.length)]
const some = (n: number) => Math.floor(rnd() * n)
const copy = <T>(v: T): T => JSON.parse(JSON.stringify(v))

const NAMES = ['Alpha', 'alpha', 'Bravo 2', 'Bravo 10', 'Çelik', 'Élan', 'zeta', 'Über', "Doedre's", 'a-b', 'a b', 'T07', 'T7', '']
const PATHS = ['', '', 'Box', 'Box/Inner', 'Box/Inner/Deep', 'Atlas', 'Atlas/One', 'box', ' Box // Inner ', 'Zed', 'Tier 2', 'Tier 10', 'Élan/x', 'Inner', 'Boxer']
interface One { id: number, name: string, folder: string }

it('writes the tree goldens', async () => {
  ;(globalThis as any).CSS = { escape: (s: string) => s }
  vi.useFakeTimers()
  const out: unknown[] = []
  for (const tool of ['atlas', 'regex', 'searches', 'builds']) {
    for (let n = 0; n < 260; n++) {
      const s = {
        items: Array.from({ length: some(9) }, (_, i) => ({ id: i + 1, name: one(NAMES), folder: one(PATHS) })) as One[],
        kept: [...new Set(Array.from({ length: some(4) }, () => one(PATHS)).map(cleanPath).filter(Boolean))],
        order: undefined as string[] | undefined, closed: [] as string[], sort: one(['manual', 'manual', 'name', 'other']), query: '', only: null as number[] | null, selected: null as number | null
      }
      let log: unknown[] = []
      let icons: Record<string, string> = {}
      const records = tool === 'searches'
      const byName = (a: One, b: One) => a.name.localeCompare(b.name)
      const sorted = (l: One[]) => s.sort === 'name' ? [...l].sort(byName) : s.sort === 'other' ? [...l].sort((a, b) => b.id - a.id) : l
      const lock = (p: string) => tool === 'regex' && (p === 'Atlas' || p.startsWith('Atlas/')) ? 'locked' : null
      const setNames = (names: string[]) => { s.kept = [...new Set(names)] }
      const state = { v: 0 }
      const focus: string[] = []
      // Nothing is cached between steps: the state isn't Vue's, so a new tree would be stale.
      const { ref } = await import('vue')
      const tick = ref(0)
      const seen = <T>(v: T): T => { void tick.value; return v }
      const tree = useSavedTree<One>({
        root: () => ({ querySelector: (q: string) => { if (q.startsWith('[data-row')) focus.push(q.slice(11, -2)); return null } }) as unknown as Element,
        items: () => seen(s.items),
        setItems: l => { s.items = l; tick.value++ },
        folderOf: i => i.folder,
        setFolder: (i, f) => { i.folder = f; log.push(['refile', i.id, f]); tick.value++ },
        nameOf: i => i.name || `#${i.id}`,
        setName: (i, name) => { i.name = name; log.push(['rename', i.id, name]); tick.value++ },
        extraFolders: () => seen(s.kept),
        setExtraFolders: l => { if (records) setNames(l); else s.kept = l; tick.value++ },
        folderOrder: () => seen(records ? s.kept : s.order),
        setFolderOrder: l => { if (records) setNames(l); else s.order = l; tick.value++ },
        closed: () => seen(s.closed),
        setClosed: l => { s.closed = l; tick.value++ },
        query: () => seen(s.query),
        matches: (i, q) => matchesQuery([i.name, i.folder], q),
        only: () => { const o = seen(s.only); return o ? i => o.includes(i.id) : null },
        sorted,
        manual: () => seen(s.sort) === 'manual',
        toManual: () => { s.sort = 'manual'; log.push(['own-order']); tick.value++ },
        foldersByName: tool === 'builds' ? undefined : () => seen(s.sort) === 'name',
        selected: () => s.selected,
        select: id => { s.selected = id; log.push(['select', id]) },
        remove: l => { log.push(['remove', l.map(i => i.id)]) },
        note: t => { log.push(['note', t]) },
        folderLocked: tool === 'regex' ? lock : undefined,
        open: i => { log.push(['open', i.id]) },
        moveFolderAs: tool === 'builds' ? () => {} : undefined,
        onFolderMoved: (from, to) => { log.push(['moved', from, to]); if (records) s.kept = s.kept.map(f => isUnder(f, from) ? movedPath(f, from, to) : f) }
      })
      const saved = () => copy({ items: s.items, kept: s.kept, order: s.order ?? null, closed: s.closed, sort: s.sort, selected: s.selected, sorted: s.sort === 'manual' ? null : sorted(s.items).map(i => i.id) })
      const target = (key: string) => ({ closest: () => key === 'none' ? null : { dataset: { row: key }, getBoundingClientRect: () => ({ top: 0, height: 100 }) } })
      const steps: unknown[] = []
      const start = saved()
      for (let k = 0; k < 24; k++) {
        const rows = tree.rows.value.filter(r => r.kind !== 'new-folder')
        const row = rows.length ? one(rows) : null
        const items = rows.filter(r => r.kind === 'item')
        const item = items.length ? one(items) as any : null
        const what = one(['click', 'click', 'drop', 'drop', 'drop', 'drop', 'alt', 'alt', 'alt', 'edit', 'edit', 'new', 'toggle', 'sort', 'filter', 'resort', 'all', 'remove', 'inside'])
        log = []
        focus.length = 0
        let op: Record<string, unknown> = { op: 'none' }
        if (what === 'click' && item) {
          const e = { shiftKey: rnd() < 0.35, ctrlKey: rnd() < 0.35, metaKey: false, detail: one([1, 1, 2]) }
          tree.rowClick(e as any, item.item)
          op = { op: 'click', id: item.item.id, shift: e.shiftKey, ctrl: e.ctrlKey, again: e.detail > 1 }
        } else if (what === 'drop' && row) {
          tree.dragStart({ preventDefault () {} } as any, row)
          const on = one([...rows.map(r => r.key), ...rows.map(r => r.key), 'top', 'none'])
          const y = one([10, 29, 40, 60, 90])
          const e = { target: target(on), clientY: y, preventDefault () {} }
          tree.dragOver(e as any)
          const marks = rows.map(r => tree.dropMark(r.key))
          const top = tree.dropAt.value?.kind === 'top'
          const closed = s.closed
          const held = rnd() < 0.3
          if (held) vi.advanceTimersByTime(600)
          const opened = held && s.closed !== closed
          const wasDrag = tree.drag.value
          tree.dropHere(e as any)
          op = { op: 'drop', from: row.key, on, y: y / 100, marks, top, held, opened, drag: wasDrag }
        } else if (what === 'alt' && row) {
          const key = one(['ArrowUp', 'ArrowDown', 'ArrowLeft'])
          const e = { altKey: true, key, preventDefault () {}, stopPropagation () {} } as any
          if (row.kind === 'item') tree.itemAltKeys(e, row.item)
          else if (row.kind === 'folder') tree.folderAltKeys(e, row.node.path)
          op = { op: 'alt', on: row.key, key }
        } else if (what === 'edit' && row) {
          const kind = one(['rename', 'move'] as const)
          const group = row.kind === 'item' && kind === 'move' && rnd() < 0.5
          if (row.kind === 'item') tree.startEdit('item', String(row.item.id), kind, group ? tree.groupOf(row.item).map(i => i.id) : undefined)
          else if (row.kind === 'folder') tree.startEdit('folder', row.node.path, kind)
          const start = tree.editing.value ? tree.draft.value : null
          const said = one([start ?? '', 'New', ' New / Box ', 'Box', 'Atlas', 'Atlas/New', '', 'a//b\\c', 'Box/Inner', 'Zed'])
          tree.draft.value = said
          tree.finishEdit()
          op = { op: 'edit', on: row.key, kind, group, start, said }
        } else if (what === 'new') {
          const parent = one(['', ...tree.folders.value])
          tree.startFolder(parent)
          const drawn = tree.rows.value.map(r => r.key)
          const said = one(['New', '', ' x/y ', 'Box', 'Inner'])
          tree.draft.value = said
          if (rnd() < 0.2) { tree.cancelEdit(); op = { op: 'new', parent, drawn, said: null } } else { tree.finishEdit(); op = { op: 'new', parent, drawn, said } }
        } else if (what === 'toggle' && row?.kind === 'folder') { tree.toggleFolder(row.node.path); op = { op: 'toggle', path: row.node.path } }
        else if (what === 'sort') { const p = one(['', ...tree.folders.value]); tree.sortFolder(p); op = { op: 'sort', path: p } }
        else if (what === 'filter') { s.query = one(['', '', 'a', 'box', 'ü', 'nothing']); if (tool === 'searches') s.only = rnd() < 0.3 ? s.items.filter(() => rnd() < 0.5).map(i => i.id) : null; tick.value++; op = { op: 'filter' } }
        else if (what === 'resort') { s.sort = one(['manual', 'name', 'other']); tick.value++; op = { op: 'resort' } }
        else if (what === 'all') { const open = rnd() < 0.7; if (open) tree.openAll(); else tree.foldAll(); op = { op: 'all', open } }
        else if (what === 'remove' && item) {
          tree.removeGroup(item.item)
          op = { op: 'remove', id: item.item.id }
        } else if (what === 'inside') { const p = one(['', ' Box ', ...tree.folders.value]); op = { op: 'inside', path: p, ids: tree.inFolder(p).map(i => i.id) } }
        await nextTick()
        const q = s.query.trim()
        const only = q || s.only ? s.items.filter(i => matchesQuery([i.name, i.folder], q) && (!s.only || s.only.includes(i.id))).map(i => i.id) : null
        steps.push({ ...op, log: copy(log), focus: [...focus], after: { ...saved(), only, picked: [...tree.picked.value], folders: tree.folders.value, rows: tree.rows.value.map(r => r.kind === 'folder' ? [r.key, r.depth, r.node.total, r.open] : [r.key, r.depth]) } })
      }
      void state; void icons
      out.push({ kind: 'session', tool, start, steps })
    }
  }
  vi.useRealTimers()

  // Undo, with things added meanwhile.
  for (let n = 0; n < 200; n++) {
    const list = Array.from({ length: 1 + some(6) }, (_, i) => ({ id: i + 1, n: `${i}` }))
    const ids = list.filter(() => rnd() < 0.5).map(i => i.id)
    const gone = removeEntries(list, ids)
    if (!gone) continue
    const now = gone.list.filter(() => rnd() < 0.8)
    for (let k = some(3); k > 0; k--) now.push({ id: nextId(now), n: 'new' })
    out.push({ kind: 'undo', list, ids, left: gone.list, now, back: gone.restore(now, nextId) })
  }

  const words = [...NAMES, ...'_ - , ; : ! ? . \' " ( ) [ ] { } @ * / \\ & # % ` ^ + < = > | ~ $ 0 1 9 a A b B z Z é è ê ë ē ě É e E ö ó ò ô ő ø ñ ń ň ç ć č ü û ú ä á à â å ã ā ż ź ž š ś ş ğ İ'.split(' '),
    'Tier 1', 'Tier 2', 'Tier 10', 'Tier 010', 'tier 2b', '10', '9', '09', '1.5', '1.10', 'Maelström Staff', 'Maelstrom Staff', 'maelstrom staff', 'résumé', 'resume', 'Resume', 'co-op', 'coop', 'co op', 'Vaal Orb', 'Vaal  Orb', 'x', 'xy', 'Orb’s', "Orb's", 'Привет', '物品']
  for (const a of words) for (const b of words) out.push({ kind: 'names', a, b, plain: Math.sign(a.localeCompare(b)), numbers: Math.sign(a.localeCompare(b, undefined, { numeric: true })) })
  fs.writeFileSync(path.join(__dirname, 'tree.ndjson.gz'), gzipSync(out.map(l => JSON.stringify(l)).join('\n'), { level: 9 }))
  console.log(out.length, 'lines')
})
