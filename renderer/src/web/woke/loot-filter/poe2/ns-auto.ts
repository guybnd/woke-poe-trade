// A newer NeverSink PoE 2 filter, taken in (nsupdate pick B, "Update by
// itself"): the editor's Update (store.updateNeverSink), then a save with your
// changes on top. On its own (`auto`) it never reloads in game: a reload types
// /itemfilter into chat, so it waits for the dock's Reload, pressed by you.
import type { useLoot2 } from './store'
import type { Poe2LootState } from './edits'

type Store = Pick<ReturnType<typeof useLoot2>, 'dirty' | 'nsUnsaved' | 'error' | 'changes' | 'updateNeverSink' | 'saveAfterRunning' | 'reloadIfAllowed'>

export type NsUpdateResult =
  | { kind: 'failed', reason: string }
  // In, but your unsaved changes wait for the editor's Save, and it with them.
  | { kind: 'unsaved', to: string }
  // `carried`: you had changes of your own, and they came along.
  | { kind: 'saved', from: string, to: string, carried: boolean, created: boolean }

export async function runNsUpdate (store: Store, state: () => Poe2LootState, auto: boolean): Promise<NsUpdateResult> {
  const unsaved = store.dirty.value || store.nsUnsaved.value
  const from = state().ns.version ?? ''
  if (!await store.updateNeverSink()) return { kind: 'failed', reason: store.error.value ?? 'the download failed.' }
  const to = state().ns.version ?? ''
  // On its own: a change you made during the download isn't saved for you.
  if (unsaved || (auto && store.dirty.value)) return { kind: 'unsaved', to }
  const res = await store.saveAfterRunning()
  if (!res) return { kind: 'failed', reason: store.error.value ?? `NeverSink ${to} is in, but it wasn't saved.` }
  if (!auto && !res.created) store.reloadIfAllowed()
  return { kind: 'saved', from, to, carried: store.changes.value > 0, created: res.created }
}
