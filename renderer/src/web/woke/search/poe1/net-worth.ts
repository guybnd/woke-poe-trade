// Your money in PoE 1's Ctrl+Space: net worth, what to sell, your runs, sales
// and Faustus listings, from what the Net worth tool saved. Read as the
// palette opens, while that tool is on.
import { shallowRef } from 'vue'
import type { ShallowRef } from 'vue'
import { AppConfig } from '@/web/Config'
import { isWidgetTypeOn } from '../../modules'
import { cheapestKey, isCheapestDoc } from '../../net-worth/cheapest'
import type { CheapestDoc } from '../../net-worth/cheapest'
import { glanceKey, isGlance } from '../../net-worth/glance'
import type { Glance } from '../../net-worth/glance'
import { lineOutKey } from '../../net-worth/line-out-store'
import type { LineOutDoc } from '../../net-worth/line-out-store'
import { isPendingDoc, pendingKey } from '../../net-worth/pending'
import type { PendingDoc } from '../../net-worth/pending'
import { isLastRun, isRunBoard, isRunGlance, lastRunKey, runBoardKey, runGlanceKey } from '../../net-worth/runs'
import type { LastRun, RunBoard, RunGlance } from '../../net-worth/runs'
import type { Sale } from '../../net-worth/sales'
import { NET_WORTH_TYPE } from '../../net-worth/widget'
import { hostRequest } from '../../shared/host'
import { netWorthDocs } from '../../shared/net-worth-docs'
import { rateTime } from '../../shared/rate-time-now'
import { listedLookup } from '../lookups/listed'
import { netWorthLookup, worthSellingLookup } from '../lookups/net-worth'
import { runsLookup } from '../lookups/runs'
import { salesLookup } from '../lookups/sales'
import type { SearchProvider } from '../provider'

const league = () => isWidgetTypeOn(AppConfig(), NET_WORTH_TYPE) ? AppConfig().leagueId : undefined

// One of its saved documents, for the league picked; another league's, or
// none, is null. `strict`: a failed read is null too, not what was there.
function readInto<T extends { league: string }> (to: ShallowRef<T | null>, league: string, key: string, is: (doc: unknown) => doc is T, strict = false) {
  hostRequest('doc-get', { collection: netWorthDocs(), key })
    .then((d: unknown) => { to.value = is(d) && d.league === league ? d : null })
    .catch(() => { if (strict) to.value = null })
}

// The per hour numbers: its small saved glance, and the runs'.
const glance = shallowRef<Glance | null>(null)
const run = shallowRef<RunGlance | null>(null)
const board = shallowRef<RunBoard | null>(null)
const last = shallowRef<LastRun | null>(null)
function loadGlances () {
  const l = league()
  if (!l) { glance.value = run.value = board.value = last.value = null; return }
  readInto(last, l, lastRunKey(l), isLastRun)
  readInto(board, l, runBoardKey(l), isRunBoard)
  readInto(run, l, runGlanceKey(l), isRunGlance)
  readInto(glance, l, glanceKey(l), isGlance)
}
export const netWorth: SearchProvider = { id: 'net-worth', lookup: () => netWorthLookup(glance.value), open: loadGlances }
export const worthSelling: SearchProvider = { id: 'worth-selling', lookup: () => worthSellingLookup(glance.value) }
export const runs: SearchProvider = { id: 'runs', lookup: () => runsLookup(run.value, rateTime(), board.value, last.value) }

// Your sales (Net worth's trade history): the file main keeps. The stash
// reader off: no answer, no card.
const sold = shallowRef<Sale[] | null>(null)
// Your Faustus listings as Net worth last read them (Sales › Listed), and its
// Still cheapest? checks.
const listings = shallowRef<PendingDoc | null>(null)
const checks = shallowRef<CheapestDoc | null>(null)
// Sales and listings you left out of Net worth's totals.
const NONE_OUT = { sale: new Set<string>(), listed: new Set<string>() }
const leftOut = shallowRef<{ sale: ReadonlySet<string>, listed: ReadonlySet<string> }>(NONE_OUT)
function loadSales () {
  const l = league()
  leftOut.value = NONE_OUT
  if (!l) { sold.value = listings.value = checks.value = null; return }
  hostRequest('doc-get', { collection: netWorthDocs(), key: lineOutKey(l) })
    .then((d) => {
      const doc = d as Partial<LineOutDoc> | null
      if (doc?.league === l) leftOut.value = { sale: new Set(Array.isArray(doc.sale) ? doc.sale : []), listed: new Set(Array.isArray(doc.listed) ? doc.listed : []) }
    })
    .catch(() => {})
  readInto(checks, l, cheapestKey(l), isCheapestDoc, true)
  readInto(listings, l, pendingKey(l), isPendingDoc, true)
  hostRequest('trade-history', { league: l, read: 'none' })
    .then((r) => {
      const list = r && typeof r === 'object' ? (r as { league?: unknown, sales?: unknown }) : null
      sold.value = list?.league === l && Array.isArray(list.sales) ? list.sales as Sale[] : null
    })
    .catch(() => { sold.value = null })
}
export const sales: SearchProvider = { id: 'sales', lookup: () => salesLookup(sold.value, leftOut.value.sale), open: loadSales }
export const listed: SearchProvider = {
  id: 'listed',
  lookup: () => {
    const w = AppConfig().widgets.find(w => w.wmType === NET_WORTH_TYPE) as { staleDays?: number, countListed?: boolean } | undefined
    return listedLookup(listings.value, sold.value, w?.staleDays, w?.countListed !== false, checks.value, leftOut.value.listed)
  }
}
