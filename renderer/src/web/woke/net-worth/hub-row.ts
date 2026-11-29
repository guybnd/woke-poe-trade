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
