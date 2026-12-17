// Island Rumours (PoE 2, Uncharted Waters panel): Guy's tier list from
// RuneTracker, and the nearest-rumour match. The lines are handwritten and
// OCR mangles them ("Nothin' to drink" can come back as "Lodoiw' to c(riwk"),
// but there are only nineteen rumours, so the closest one is enough as long
// as it's clearly closer than the next.
import data from './data/rumours.json'
import { editDistance, normalizeWords } from './text'

export interface Rumour {
  id: string
  name: string
  // Other wordings the game prints ("Nothin' to drink").
  aliases: string[]
  // The map it charts, and what that map is good for.
  map: string
  mods: string
  rating: string
  category: 'standard' | 'unique' | 'boss'
}

export const RUMOURS = data.rumours as Rumour[]

// Edits a rumour line may be off by and still be named.
const MAX_DISTANCE = 9
// The best match must beat a different rumour by this many edits.
const MIN_MARGIN = 2
// Map titles are printed in the clean block font: a tighter bar.
const MAX_MAP_DISTANCE = 3

const RATING_ORDER = ['S+', 'S', 'A+', 'A', 'B+', 'B', 'C+', 'C', 'D']

// Lower is better; unknown ratings sort last.
export function ratingRank (rating: string | null | undefined): number {
  const i = RATING_ORDER.indexOf((rating ?? '').trim().toUpperCase())
  return i < 0 ? RATING_ORDER.length : i
}

const CANDIDATES: Array<[string, Rumour]> = RUMOURS.flatMap(r =>
  [r.name, ...r.aliases].map(t => [normalizeWords(t), r] as [string, Rumour]).filter(([t]) => t.length > 0))
const MAPS: Array<[string, Rumour]> = RUMOURS.map(r => [normalizeWords(r.map), r])

function nearest (candidates: Array<[string, Rumour]>, text: string | null | undefined, max: number): { rumour: Rumour, distance: number } | null {
  const norm = normalizeWords(text ?? '')
  if (!norm) return null
  let best: Rumour | null = null
  let bestD = Infinity
  let runnerUp = Infinity
  for (const [cand, r] of candidates) {
    const d = editDistance(norm, cand, max)
    if (d < 0) continue
    if (d < bestD) {
      // A rumour's own alias one edit further away isn't a competing answer.
      if (best && best !== r) runnerUp = bestD
      best = r
      bestD = d
    } else if (best !== r && d < runnerUp) {
      runnerUp = d
    }
  }
  if (!best) return null
  if (runnerUp !== Infinity && runnerUp - bestD < MIN_MARGIN) return null
  return { rumour: best, distance: bestD }
}

export function matchRumour (line: string | null | undefined) {
  return nearest(CANDIDATES, line, MAX_DISTANCE)
}

export function matchRumourMap (title: string | null | undefined) {
  return nearest(MAPS, title, MAX_MAP_DISTANCE)
}

export interface RatedRumour {
  text: string
  rumour: Rumour | null
  best: boolean
}

// Names each line and stars the best-rated one (first on a tie).
export function rateRumourLines (lines: string[]): RatedRumour[] {
  const out: RatedRumour[] = lines.map(text => ({ text, rumour: matchRumour(text)?.rumour ?? null, best: false }))
  let best = -1
  for (let i = 0; i < out.length; i++) {
    const r = out[i].rumour
    if (r && (best < 0 || ratingRank(r.rating) < ratingRank(out[best].rumour!.rating))) best = i
  }
  if (best >= 0) out[best].best = true
  return out
}
