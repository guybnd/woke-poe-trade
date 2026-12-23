// Ctrl+Space's crafts and Pantheon tables: data files, not JS chunks, read on
// first open. Null when a read fails; the next open tries again.
import { liveJson } from '@/web/woke/app/live-json'
import type { CraftData } from './craft'
import type { PantheonData } from './pantheon'

export const loadCraftTable = liveJson<CraftData>('craft-data.json', undefined, { orNull: true, bundled: true }).load
export const loadPantheonTable = liveJson<PantheonData>('pantheon-data.json', undefined, { orNull: true, bundled: true }).load
