// The hover behind a price check mod row's tier tooltip (mod-tip.ts), shared
// by the picked row (FilterModifier.vue) and PoE mode's unpicked line
// (FilterLinePoe.vue). Over the mod's text it waits a moment, so passing over
// rows shows nothing; over the tier label ("T2") it opens at once (Guy).
import { onBeforeUnmount } from 'vue'
import type { ParsedItem } from '@/parser'
import { FilterTag } from '@/web/price-check/filters/interfaces'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import { hideTip, showTipAt, tip } from '@/web/woke/ui/tooltip/tooltip'
import type { TipContent } from '@/web/woke/ui/tooltip/tooltip'

/** A row that may have tiers: one rolled mod, not a property or a mercenary's gem. */
export function mayHaveTiers (f: StatFilter): boolean {
  return !f.mercenary && !!f.roll && f.sources.length === 1 && f.tag !== FilterTag.Property
}

const TEXT_DELAY_MS = 250

// The first price check with a tiered row reads the tier data in the
// background, so the tier label's table opens at once on the first hover.
let warmed = false
function warmSoon () {
  if (warmed) return
  warmed = true
  const go = () => { import('./mod-tip').then(m => m.warmModTip()).catch(() => { warmed = false }) }
  if (typeof requestIdleCallback === 'function') requestIdleCallback(go, { timeout: 2000 })
  else setTimeout(go, 500)
}

export function useModTipHover (get: () => { item?: ParsedItem, filter: StatFilter }) {
  const first = get()
  if (first.item && mayHaveTiers(first.filter)) warmSoon()
  let timer: ReturnType<typeof setTimeout> | undefined
  let on = false
  // The table this row showed: a later tooltip (a listing's, after the deferred
  // hide below) is another's, and stays.
  let shown: TipContent | null = null
  // Each hover gets a number, so a slow answer for an old hover never shows.
  let seq = 0
  // Leaving waits a tick to hide, so sliding from the tier label onto the text
  // (or back) moves the table instead of closing it and waiting again.
  let hiding: ReturnType<typeof setTimeout> | undefined
  function hideNow () {
    clearTimeout(hiding)
    hiding = undefined
    if (on) { on = false; if (tip.value?.content === shown) hideTip() }
  }
  function open (el: HTMLElement, delay: number) {
    const { item, filter } = get()
    const moving = hiding != null
    clearTimeout(hiding)
    hiding = undefined
    if (!item || !mayHaveTiers(filter)) { hideNow(); return }
    clearTimeout(timer)
    const mine = ++seq
    const run = () => {
      import('./mod-tip')
        .then(({ modTipFor }) => modTipFor(item, filter))
        .then(content => {
          if (mine !== seq || !content || !el.isConnected || !el.matches(':hover')) return
          on = true
          shown = content
          showTipAt(el, content)
        })
        // No data or a stale chunk after an update: no tooltip, as before.
        .catch(() => {})
    }
    // From the tier label onto the text, the table is already up: move it, no gap.
    if (delay > 0 && !(moving && on)) timer = setTimeout(run, delay)
    else run()
  }
  /** Over the mod's text: after a moment. */
  function enter (e: MouseEvent) { open(e.currentTarget as HTMLElement, TEXT_DELAY_MS) }
  /** Over the tier label: at once. */
  function enterNow (e: MouseEvent) { open(e.currentTarget as HTMLElement, 0) }
  function leave () {
    clearTimeout(timer)
    seq++
    if (!on) return
    clearTimeout(hiding)
    hiding = setTimeout(hideNow, 0)
  }
  onBeforeUnmount(() => { clearTimeout(timer); seq++; hideNow() })
  return { enter, enterNow, leave }
}
