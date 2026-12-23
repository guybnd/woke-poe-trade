// The no-app copy (WOKEPOET-861): a filter one Strictness looser than yours,
// in a file of its own, safe to play on for weeks without woke running. And
// the startup check that the saved filter's prices aren't days old.

import { LEVEL_NAMES } from './strictness'

// Not WOKE_MARK: the editor reads files with that mark as its own output.
export const NO_APP_MARK = '# WOKE-NO-APP-COPY'

// Days after which the saved filter's prices are worth a rebuild (Guy: 3).
export const OLD_PRICES_DAYS = 3

// The copy's Strictness, picked as you save it (Guy's pick C): yours, one
// looser, two looser; never below Soft, and no level twice.
export function copyChoices (level: number): Array<{ level: number, looser: number }> {
  const out: Array<{ level: number, looser: number }> = []
  for (let looser = 0; looser <= 2; looser++) {
    const l = Math.max(0, level - looser)
    if (!out.some(c => c.level === l)) out.push({ level: l, looser })
  }
  return out
}

export function choiceLabel (c: { looser: number }, name: string): string {
  return `${['Your Strictness', 'One looser', 'Two looser'][c.looser]} (${name})`
}

export function looserLevel (level: number): number {
  return Math.max(0, level - 1)
}

const stemOf = (name: string) => name.replace(/\.filter$/i, '')

// "NeverSink (woke).filter" -> "NeverSink (offline).filter" (Guy's name: a
// frozen copy for play without woke; "(no app)"/"(export)" files still count).
export function noAppName (output: string): string {
  const stem = stemOf(output).replace(/\s*\(woke\)\s*$/i, '').trim() || 'Loot filter'
  return `${stem} (offline).filter`
}

export function isNoAppName (name: string | null | undefined): boolean {
  return !!name && /\((offline|no app|export)\)(\.filter)?$/i.test(name.trim())
}

export function dayLabel (ts: number): string {
  return new Date(ts).toLocaleDateString('en-GB', { day: 'numeric', month: 'short', year: 'numeric' })
}

const COUNT = ['', 'one', 'two']
export function noAppHeader (o: { at: number, league: string | null, level: string, from: string | null, pricesAt: number | null, leagueStart?: boolean }): string[] {
  const looser = o.from ? LEVEL_NAMES.indexOf(o.from) - LEVEL_NAMES.indexOf(o.level) : 0
  return [
    NO_APP_MARK,
    `# Offline copy, made ${dayLabel(o.at)}${o.league ? ` for ${o.league}` : ''}.`,
    o.from ? `# ${o.level}: ${COUNT[looser] ?? looser} looser than your ${o.from}.` : `# ${o.level}.`,
    // Your own filter is looser than this just now (league-start.ts).
    ...(o.leagueStart ? ['# League start: not included.'] : []),
    o.pricesAt ? `# Prices from ${dayLabel(o.pricesAt)}. Make a new one in woke when you can.` : '# Made without prices. Make a new one in woke when you can.',
    '# woke never writes to this file again; your woke filter is a separate file.',
    ''
  ]
}

// Whole days the saved filter's prices are behind, when it's worth saying:
// over OLD_PRICES_DAYS, and the prices now are fresher than the file's.
export function oldPricesDays (savedAt: number | null | undefined, pricesNow: number | null | undefined, now: number): number | null {
  if (!savedAt || !pricesNow) return null
  const days = (now - savedAt) / 86400000
  if (days < OLD_PRICES_DAYS) return null
  // A rebuild only helps with newer prices to rebuild from.
  if (pricesNow - savedAt < 12 * 3600000) return null
  return Math.floor(days)
}
