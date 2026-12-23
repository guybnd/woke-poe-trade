// A seller's repeated listings folded into one: same seller, same price, and
// whatever else must match (corrupted or not, the same stats). Copies asking
// different prices stay apart, so no row hides a dearer or cheaper one.
export interface FoldListing {
  id: string
  accountName: string
  priceAmount: number
  priceCurrency: string
  stackSize?: number
  hasFee: boolean
}
// memberIds: every listing folded into the row (the Listed bar drops them all with it).
export type Folded<T> = T & { listedTimes: number, memberIds: string[] }

export function foldSellerListings<T extends FoldListing> (listings: ReadonlyArray<T | null | undefined>, opts: {
  // Instant buyout listings fold too; otherwise each keeps its own row.
  foldFee: boolean
  same: (a: T, b: T) => boolean
}): Array<Folded<T>> {
  const out: Array<Folded<T>> = []
  for (const result of listings) {
    // Pages land in order: the first gap is where loading has got to.
    if (result == null) break
    const row = result.hasFee && !opts.foldFee
      ? undefined
      : out.find(added => added.accountName === result.accountName &&
        added.priceCurrency === result.priceCurrency &&
        added.priceAmount === result.priceAmount &&
        opts.same(added, result))
    if (!row) {
      out.push({ listedTimes: 1, ...result, memberIds: [result.id] })
      continue
    }
    row.memberIds.push(result.id)
    if (row.stackSize || result.stackSize) {
      // The site leaves the size off a single item: it counts as 1.
      row.stackSize = (row.stackSize || row.listedTimes) + (result.stackSize || 1)
      row.listedTimes = 1
    } else {
      row.listedTimes += 1
    }
  }
  return out
}

// How many copies each seller's run of listings has, whatever they ask: one
// seller's ladder of prices counts once, so the opening fetch keeps loading
// until enough sellers are in. A run may have one other seller's row inside.
export function sellerRuns (rows: ReadonlyArray<{ accountName: string, listedTimes: number }>): number[] {
  const runs: Array<{ seller: string, copies: number }> = []
  for (const r of rows) {
    const run = runs.slice(-2).find(x => x.seller === r.accountName)
    if (run) run.copies += r.listedTimes
    else runs.push({ seller: r.accountName, copies: r.listedTimes })
  }
  return runs.map(r => r.copies)
}
