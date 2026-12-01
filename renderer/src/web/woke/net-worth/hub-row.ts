// The Per hour box's hideout row (NetWorthPanel): Hideout, Stash in hideout.
// Hideout is all hideout and town time, the same as the time bar's: the stash
// is read only on entering your hideout, so a stay before a map shares its
// read with that map, and hubOnlyMs (no map between two reads) is nearly
// always 0. The stash's own change can only be told apart for reads with no
// map in them, so Stash in hideout is null (a dash) without one.
import type { PlayRate } from './play-time'

export interface HubTiles {
  ms: number
  tip: string
  hubChaos: number | null
  hubTip: string
}

export function hubTiles (r: PlayRate, fromLog: boolean, inRate: boolean): HubTiles {
  // Reads with no map in them (hideout, AFK or closed): their stash change.
  const apart = r.hubOnlyMs >= 60_000 || r.hubChaos !== 0
  return {
    ms: r.hubMs,
    tip: !fromLog
      ? 'Client.txt not found: hideout time can\'t be told apart, so it\'s in the per hour'
      : `Hideout and town time in the window: crafting, trading. ${inRate ? 'Counted in the per hour, except stretches with no map between two stash reads' : 'Not in the per hour'}`,
    hubChaos: apart ? r.hubChaos : null,
    hubTip: apart
      ? 'What the stash did between reads with no map in between (hideout, AFK or the game closed): orbs used, sales collected, things bought'
      : 'The stash is read when you enter your hideout, so a hideout stay before a map is counted with that map. This shows only for time with no map between two reads'
  }
}

// Played's hover: the parts it adds up from, and the time the bar shows that
// isn't in it. Hideout-only stretches (no map between two stash reads) are
// apart from the rate, so the bar's Maps + Hideout can be more than Played.
export function playedTip (r: PlayRate, fromLog: boolean, withHub: boolean, withOff: boolean, span: (ms: number) => string): string {
  if (!fromLog) return 'Client.txt not found: all time between stash reads counts'
  const hubIn = withHub ? Math.max(0, r.hubMs - r.hubOnlyMs) : 0
  const offIn = withOff ? Math.max(0, r.playMs - r.mapMs - r.otherMs - hubIn) : 0
  const parts = ([['Maps', r.mapMs], ['other areas', r.otherMs], ['hideout', hubIn], ['closed or AFK', offIn]] as const)
    .filter(([, ms]) => ms >= 60_000).map(([label, ms]) => `${label} ${span(ms)}`)
  const head = parts.length > 1 ? `Played ${span(r.playMs)} = ${parts.join(' + ')}` : `Played ${span(r.playMs)}${parts.length ? `: ${parts[0]}` : ''}`
  const out = [
    r.hubOnlyMs >= 60_000 && withHub ? `${span(r.hubOnlyMs)} in hideout with no map between two stash reads (its stash change is Stash in hideout)` : '',
    !withHub && r.hubMs >= 60_000 ? `${span(r.hubMs)} in hideout and town` : '',
    r.offMs - offIn >= 60_000 ? `${span(r.offMs - offIn)} closed or AFK${withOff ? ' with no map between two stash reads' : ''}` : ''
  ].filter(Boolean)
  return out.length ? `${head}\nNot in it: ${out.join(', ')}` : head
}

// Net's hover: what it adds up from. `inflationChaos`: the price moves in it
// (null when they're left out); `soldChaos`: the window's sales, which aren't
// in it until their currency reaches the stash.
export function netTip (r: PlayRate, inflationChaos: number | null, soldChaos: number, amount: (chaos: number) => string): string {
  const lines = [r.hubChaos !== 0
    ? `Net ${amount(r.chaos)} = in the per hour ${amount(r.rateChaos)} + Stash in hideout ${amount(r.hubChaos)}`
    : `Net ${amount(r.chaos)}: the stash's whole change in the window, maps and hideout`]
  if (inflationChaos != null) lines.push(`Of it, inflation (price moves on what you held) ${amount(inflationChaos)}, loot ${amount(r.chaos - inflationChaos)}`)
  if (soldChaos) lines.push(`Sold ${amount(soldChaos)} isn't added: a sale counts when its currency reaches your stash`)
  return lines.join('\n')
}
