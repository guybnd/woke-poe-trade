// data/poe2/trials.json, read once for both readers: Ctrl+Space's trial guide
// (trials.ts) and the Map mods window's Trials tab (map-mods/poe2/Poe2Trials.vue).
import { dataFileUrl, onSharedDataChange } from '@/web/woke/app/live-data'
import { shallowRef } from 'vue'
import type { TrialsFile } from './trials-guide'

export const trialsFile = shallowRef<TrialsFile | null>(null)
let job: Promise<TrialsFile> | null = null
onSharedDataChange(() => { job = null })

// One read for every caller; a failed one is dropped, so the next ask tries again.
export function loadTrialsFile (): Promise<TrialsFile> {
  if (!job) {
    const mine = fetch(dataFileUrl('poe2/trials.json'))
      .then(r => { if (!r.ok) throw new Error(`trials.json: HTTP ${r.status}`); return r.json() as Promise<TrialsFile> })
      .then(f => { trialsFile.value = f; return f })
      .catch((e: unknown) => { if (job === mine) job = null; throw e })
    job = mine
  }
  return job
}
