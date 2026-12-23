// Installed apps download stats.ndjson from master, so a changed line reaches
// apps whose code was written for the old one. A line whose right values would
// make an older app search wrongly keeps the values that app was released with,
// and has the right ones under `now`, which older apps skip and this app reads
// (src/assets/data/index.ts). Which way round "reduced" stats are stored
// (trade.inverted, 2026-12-23): apps up to 1.330.46 also turned the number of a
// mod added by hand, so "Herald of Ash has 20% reduced Reservation" asked for -20.
// `now` can go once apps that old no longer matter.

/** @returns {any} the line with its right values, as the app reads it */
export function currentStat (stat) {
  if (!stat.now) return stat
  const { now, ...out } = stat
  const { inverted, ...rest } = now
  Object.assign(out, rest)
  if (inverted) out.trade = { ...out.trade, inverted }
  return out
}

/** A line's right values under `now`, the released ones in their usual place. */
export function released (stat, was) {
  const now = {}
  const out = { ...stat }
  if (stat.better !== was.better) {
    now.better = stat.better
    out.better = was.better
  }
  // A new wording goes in the usual place too: lines are found by those.
  const key = m => m.advanced ?? m.string
  const known = new Set(was.matchers.map(key))
  const matchers = [...was.matchers, ...stat.matchers.filter(m => !known.has(key(m)))]
  if (JSON.stringify(stat.matchers) !== JSON.stringify(matchers)) now.matchers = stat.matchers
  out.matchers = matchers
  if (stat.trade.inverted && !was.trade.inverted) {
    now.inverted = true
    out.trade = { ...stat.trade }
    delete out.trade.inverted
  }
  return Object.keys(now).length ? { ...out, now } : stat
}

/** For a data build: built lines (right values only) as they ship. A line
 *  shipped with `now` keeps what older apps read, and so does a line that is
 *  now stored the other way round. */
export function forReleasedApps (built, shipped) {
  const before = new Map(shipped.filter(s => !s.stats).map(s => [s.ref, s]))
  return built.map(s => {
    const was = before.get(s.ref)
    if (!was || s.stats) return s
    return was.now || (s.trade.inverted && !was.trade.inverted) ? released(s, was) : s
  })
}
