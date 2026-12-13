// woke: which league to offer when a new one opens. The list is read at launch
// and now and then after (Leagues.ts); the leagues seen on earlier launches tell a new one apart.

const PERMANENT = ['Standard', 'Hardcore', 'Early Access Standard', '標準模式', '專家模式']

// PoE 1 names a challenge hardcore league "Hardcore <league>", PoE 2 "HC <league>".
function isHardcore (id: string) {
  return id === 'Hardcore' || id === '專家模式' || id.startsWith('Hardcore ') || id.startsWith('HC ')
}

// The hardcore league listed beside a softcore one: "Hardcore Mirage" (PoE 1)
// or "HC Conquerors of Wraeclast" (PoE 2), and Hardcore beside Standard.
function hardcoreTwin (ids: readonly string[], id: string): string | undefined {
  const names = id === 'Standard' ? ['Hardcore'] : id === '標準模式' ? ['專家模式'] : [`Hardcore ${id}`, `HC ${id}`]
  return ids.find(x => names.includes(x))
}

// Where a saved league that's gone moves to: the second listed (the challenge
// league), or the only one. A hardcore league only for a hardcore player: a
// softcore one whose pick would be hardcore (say only Standard and "HC <league>"
// are listed) goes to Standard instead, or the first softcore league. A
// hardcore player goes to the pick's hardcore twin when it's listed.
export function fallbackLeague (ids: readonly string[], saved: string | undefined): string | undefined {
  const pick = ids.length > 1 ? ids[1] : ids[0]
  if (pick == null) return pick
  if (saved != null && isHardcore(saved)) return isHardcore(pick) ? pick : hardcoreTwin(ids, pick) ?? pick
  if (!isHardcore(pick)) return pick
  return ids.find(id => id === 'Standard' || id === '標準模式') ?? ids.find(id => !isHardcore(id)) ?? pick
}

// A new league in the list, of the same kind (softcore or hardcore) as the one
// picked, that wasn't there on an earlier launch. Null before any launch was
// remembered: a first run has nothing to compare with.
export function newLeagueOffer (list: string[], known: string[] | undefined, selected: string | undefined): string | null {
  if (!known || !selected) return null
  const hardcore = isHardcore(selected)
  const fresh = list.find(id =>
    !known.includes(id) &&
    !PERMANENT.includes(id) &&
    isHardcore(id) === hardcore &&
    id !== selected)
  return fresh ?? null
}

// Leagues remembered across launches: what's listed now plus what was before,
// trimmed so a long-lived install doesn't grow it forever.
export function rememberLeagues (list: string[], known: string[] | undefined): string[] {
  const out = [...list]
  for (const id of known ?? []) if (!out.includes(id)) out.push(id)
  return out.slice(0, 40)
}

// The wait before the list is read again while the app runs: half an hour. When
// a league known to open then (`opensAt`) isn't listed yet, just after it opens,
// and every 5 minutes for its first 3 hours. Up to 2 minutes are added, so
// the apps open at a launch don't all ask at once.
const CHECK_MS = 30 * 60_000
const OPENING_CHECK_MS = 5 * 60_000
const OPENING_MS = 3 * 60 * 60_000
export function leagueCheckDelay (opensAt: number | null, now = Date.now(), spread = Math.random()): number {
  let wait = CHECK_MS
  if (opensAt != null) {
    if (now < opensAt) wait = Math.min(CHECK_MS, opensAt - now)
    else if (now - opensAt < OPENING_MS) wait = OPENING_CHECK_MS
  }
  return wait + Math.round(spread * 120_000)
}

// Waits before trying the launch read again, after 1, 2, 3 failures and on.
const RETRY_MS = [60_000, 120_000, 300_000]
export function leagueRetryDelay (failures: number): number {
  return RETRY_MS[Math.min(Math.max(failures, 1), RETRY_MS.length) - 1]
}
