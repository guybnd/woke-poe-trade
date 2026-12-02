// PoE 2's bulk exchange on the trade site is nearly empty: currency trades in
// the game's own Currency Exchange now (2 Dec 2026, Forbidden Rites: one online
// seller of Divine Orbs, none of Orbs of Annulment). With too few online
// sellers the bulk list says so, so one AFK row isn't read as the market and an
// empty list doesn't look broken (Guy's pick A, 2026-12-02). PoE 1 has no note.

// Fewer online sellers than this is too few to trust.
export const THIN_SELLERS = 3

export function thinExchangeNote (
  offers: ReadonlyArray<{ accountName: string, accountStatus: string }>,
  opts: { poe2: boolean, offline: boolean }
): string | null {
  // With offline sellers asked for, the list is what the player chose to see.
  if (!opts.poe2 || opts.offline) return null
  const online = new Set(offers.filter(o => o.accountStatus !== 'offline').map(o => o.accountName)).size
  if (online >= THIN_SELLERS) return null
  const who = online === 0 ? 'No sellers online' : `Only ${online} ${online === 1 ? 'seller' : 'sellers'} online`
  return `${who} on the trade site, too few to trust: poe.ninja's price stands. Most currency now sells in the game's Currency Exchange.`
}
