// data/poe2/trials.json, read once for both readers: Ctrl+Space's trial guide
// (trials.ts) and the Map mods window's Trials tab (map-mods/poe2/Poe2Trials.vue).
import { liveJson } from '@/web/woke/app/live-json'
import { shallowRef } from 'vue'
import type { TrialsFile } from './trials-guide'

export const trialsFile = shallowRef<TrialsFile | null>(null)
const file = liveJson<TrialsFile>('poe2/trials.json', undefined, {
  use: f => { trialsFile.value = f },
  // Once read, newer data is read at once: an open Trials tab follows it.
  changed: () => { if (trialsFile.value) loadTrialsFile().catch(() => {}) }
})

// One read for every caller; a failed one is dropped, so the next ask tries again.
export function loadTrialsFile (): Promise<TrialsFile> {
  return file.load()
}
