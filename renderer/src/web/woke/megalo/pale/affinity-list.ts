// The Affinity list (data/poe2/affinities.json), read when the Pale Sovereign
// tab first opens.
import { shallowRef } from 'vue'
import { liveJson } from '../../app/live-json'
import type { Affinity, AffinityFile } from './affinities'

export const affinityList = shallowRef<Affinity[]>([])
// Why the list didn't read (shown with Try again), or null.
export const affinitiesFailed = shallowRef<string | null>(null)

const file = liveJson<AffinityFile>('poe2/affinities.json', undefined, {
  orNull: true,
  use: f => { affinityList.value = f.list },
  failed: () => { affinitiesFailed.value = "Couldn't read the Affinity list." },
  changed: was => { affinityList.value = []; if (was) loadAffinities() }
})
export function loadAffinities () {
  affinitiesFailed.value = null
  file.load().catch(() => {})
}
