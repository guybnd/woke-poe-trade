// Net worth's saved docs (woke-docs/net-worth): PoE 1 keeps the name, PoE 2
// gets its own ("net-worth-poe2"), so a PoE 2 Standard league never reads
// PoE 1 Standard's glance, runs, listings or left-out sales (both games have
// a Standard league). Session story already reads it this way.
import { gameCollection } from '../game'

export const netWorthDocs = (): string => gameCollection('net-worth')
