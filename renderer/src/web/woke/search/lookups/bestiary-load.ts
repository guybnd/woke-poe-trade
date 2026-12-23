// The Blood Altar table (public/data/bestiary-data.json), fetched once and
// shared: the Ctrl+Space search and the price check's recipe panel both read it.
import { shallowRef } from 'vue'
import { liveJson } from '@/web/woke/app/live-json'
import type { BestiaryData } from './bestiary'

export const bestiaryData = shallowRef<BestiaryData | null>(null)
// A failed fetch can be tried again on the next open.
const file = liveJson<BestiaryData>('bestiary-data.json', undefined, { orNull: true, bundled: true, use: d => { bestiaryData.value = d } })

export async function loadBestiary (): Promise<void> {
  if (!bestiaryData.value) await file.load()
}
