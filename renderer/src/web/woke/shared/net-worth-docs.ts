// Net worth's saved docs (woke-docs/net-worth): PoE 1 keeps the name, PoE 2
// gets its own ("net-worth-poe2"), so a PoE 2 Standard league never reads
// PoE 1 Standard's glance, runs, listings or left-out sales (both games have
// a Standard league). Session story already reads it this way.
import { gameCollection } from '../game'

export const netWorthDocs = (): string => gameCollection('net-worth')

// The Net worth window's own record (net-worth/store.ts): its chart points and
// stash diffs. Session story reads the diffs for a night's best drop.
export const ledgerKey = (league: string) => `${league}-ledger`
