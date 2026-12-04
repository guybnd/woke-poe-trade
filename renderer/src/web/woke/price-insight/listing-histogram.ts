// woke: the price check's mini histogram (WOKEPOET-933 follow-up, Guy's picks B + G):
// the listings used, split into up to 8 equal slices of their price range, one column
// each. Taller = more listings asking that much; the column holding the price glows.

export interface HistogramBin {
  /** The slice's price range, in chaos. */
  from: number
  to: number
  count: number
  /** How many of them are instant buyouts. */
  instant: number
}

export interface ListingHistogram {
  bins: HistogramBin[]
  /** The tallest column's count (columns are drawn against it). */
  peak: number
  /** The column holding the price, or null when the price is outside the listings. */
  at: number | null
}

export const HISTOGRAM_BINS = 8

export function listingHistogram (
  listings: ReadonlyArray<{ chaos: number, instant?: boolean }>,
  price: number | null,
  maxBins = HISTOGRAM_BINS,
  /** The span the slices cover (the band, p10 to p90): asks outside it fall into the end
   *  columns, so one far-off listing can't squeeze the rest into a single column. */
  span?: { low: number, high: number } | null
): ListingHistogram | null {
  const kept = listings.filter(k => Number.isFinite(k.chaos))
  // Under 3 listings, or all asking the same: no shape to draw.
  if (kept.length < 3) return null
  const asks = kept.map(k => k.chaos)
  const lowest = Math.min(...asks)
  const highest = Math.max(...asks)
  if (!(highest > lowest)) return null
  const narrowed = span != null && span.high > span.low
  const min = narrowed ? Math.max(lowest, span.low) : lowest
  const max = narrowed ? Math.min(highest, span.high) : highest
  const n = Math.min(maxBins, kept.length)
  const width = (max - min) / n
  const bins: HistogramBin[] = Array.from({ length: n }, (_, i) => ({
    from: min + i * width,
    to: i === n - 1 ? max : min + (i + 1) * width,
    count: 0,
    instant: 0
  }))
  const slot = (c: number) => Math.min(n - 1, Math.max(0, Math.floor((c - min) / width + 1e-9)))
  for (const k of kept) {
    const b = bins[slot(k.chaos)]
    b.count++
    if (k.instant) b.instant++
  }
  // The end columns' words reach the cheapest and priciest asks they hold.
  bins[0].from = lowest
  bins[n - 1].to = highest
  const at = price != null && Number.isFinite(price) && price >= lowest && price <= highest ? slot(price) : null
  return { bins, peak: Math.max(...bins.map(b => b.count)), at }
}

/** One column's hover: how many listings, what they ask, how many are instant. */
export function binText (b: HistogramBin, money: (chaos: number) => string, here: boolean): string {
  const whisper = b.count - b.instant
  const kinds = b.count === 0
    ? ''
    : b.instant === 0
      ? ''
      : whisper === 0
        ? (b.count === 1 ? ', an instant buyout' : ', all instant buyouts')
        : `, ${b.instant} instant ${b.instant === 1 ? 'buyout' : 'buyouts'}, ${whisper} ${whisper === 1 ? 'whisper' : 'whispers'}`
  const what = b.count === 0 ? 'No listings' : `${b.count} ${b.count === 1 ? 'listing' : 'listings'}`
  return `${what} at ${money(b.from)} to ${money(b.to)}${kinds}${here ? '\nThe price is in this column' : ''}`
}
