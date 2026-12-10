// PoE 2's areas by the id Client.txt logs ('Generating level 1 area "G1_1"'):
// acts, interludes, towns, hideouts, waystone maps, boss arenas, trials and
// league areas, read from
// data/poe2/areas.json (built by scripts/build-poe2-areas.mjs, WOKEPOET-729 F4).
//
// PoE 2 only: the file is fetched the first time a PoE 2 tool asks, never in
// PoE 1. Import this module dynamically, like the PoE 2 item reader, so PoE 1's
// startup JS doesn't carry it. The 1.0 swap (WOKEPOET-736) only rebuilds the
// JSON file.
import { dataFileUrl, onSharedDataChange } from '@/web/woke/app/live-data'
import { isPoe2Data } from '../index'

export type Poe2AreaKind =
  | 'act' | 'interlude' | 'town' | 'hideout'
  | 'map' | 'unique-map' | 'vault' | 'hub'
  | 'boss' | 'pinnacle' | 'trial' | 'league'

export interface Poe2Area {
  name: string
  kind: Poe2AreaKind
  // Monster level.
  level: number
  // The act (campaign zones, act towns, and trials or league areas met in an act).
  act?: number
  // Interludes 1-3 (zones and their town).
  interlude?: number
  // The endgame town.
  endgame?: true
  // A Precursor Tower.
  tower?: true
  // A campaign zone with a waypoint.
  waypoint?: true
}

export interface Poe2AreaFile {
  source: string
  // The game version the data was read from.
  version: string
  areas: Record<string, Poe2Area>
}

export class Poe2Areas {
  constructor (readonly file: Poe2AreaFile) {}

  get version () { return this.file.version }

  get (areaId: string): Poe2Area | undefined {
    return Object.prototype.hasOwnProperty.call(this.file.areas, areaId) ? this.file.areas[areaId] : undefined
  }

  kind (areaId: string): Poe2AreaKind | undefined { return this.get(areaId)?.kind }

  name (areaId: string): string | undefined { return this.get(areaId)?.name }

  isTown (areaId: string) { return this.kind(areaId) === 'town' }
  isHideout (areaId: string) { return this.kind(areaId) === 'hideout' }
  // Somewhere a map run pauses, not ends: a town or a hideout.
  isTownOrHideout (areaId: string) { const k = this.kind(areaId); return k === 'town' || k === 'hideout' }
  // Run from the map device with a waystone (towers and unique maps too).
  isMap (areaId: string) { const k = this.kind(areaId); return k === 'map' || k === 'unique-map' }
  isBossArena (areaId: string) { const k = this.kind(areaId); return k === 'boss' || k === 'pinnacle' }
  isCampaign (areaId: string) { const k = this.kind(areaId); return k === 'act' || k === 'interlude' }

  // Every area of one kind, as [id, area] in id order.
  ofKind (kind: Poe2AreaKind): Array<[string, Poe2Area]> {
    return Object.entries(this.file.areas).filter(([, a]) => a.kind === kind)
  }
}

let loading: Promise<Poe2Areas> | null = null
onSharedDataChange(() => { loading = null })

// The area table, fetched once. Rejects in PoE 1, and on a failed fetch (the
// next call tries again).
export function loadPoe2Areas (): Promise<Poe2Areas> {
  if (!isPoe2Data()) return Promise.reject(new Error('PoE 2 areas are only loaded in PoE 2'))
  if (!loading) {
    loading = fetch(dataFileUrl('poe2/areas.json'))
      .then(r => {
        if (!r.ok) throw new Error(`areas.json: HTTP ${r.status}`)
        return r.json() as Promise<Poe2AreaFile>
      })
      .then(file => new Poe2Areas(file))
      .catch(e => { loading = null; throw e })
  }
  return loading
}
