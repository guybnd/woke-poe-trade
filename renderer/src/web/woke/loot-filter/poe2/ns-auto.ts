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

// The dock's notice about a newer NeverSink: it waits on your unsaved
// changes, or its own try failed (`failed`, for that version). A failed save
// after the download counts too: the version has moved by then, so there's
// no update "waiting", and without this the dock said nothing.
export interface NsNoticeInput {
  updateWaiting: boolean
  // A filter you use (saved once).
  saved: boolean
  latest: string | null
  version: string | null
  buildPending: boolean
  unsaved: boolean
  failed: { version: string, reason: string } | null
  // The version Not now was pressed for.
  seen: string | number | undefined
}
export interface NsNotice { version: string, failed: boolean, text: string }

export function nsNoticeFor (x: NsNoticeInput): NsNotice | null {
  if (!x.saved || !x.latest || x.buildPending || x.seen === x.latest) return null
  const failed = x.failed?.version === x.latest ? x.failed.reason : null
  if (failed) {
    return {
      version: x.latest,
      failed: true,
      text: x.version === x.latest
        ? `NeverSink ${x.latest} is in, but your filter wasn't saved with it: ${failed}`
        : `NeverSink ${x.latest} is out (you have ${x.version ?? 'an older one'}). It couldn't update on its own: ${failed}`
    }
  }
  if (!x.updateWaiting || !x.unsaved) return null
  return { version: x.latest, failed: false, text: `NeverSink ${x.latest} is out (you have ${x.version ?? 'an older one'}). You have unsaved changes, so it waits for you. Your own changes carry over.` }
}
