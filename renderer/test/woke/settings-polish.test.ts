// Settings polish (WOKEPOET-1097): the updater's status chip, search values
// per game, and the changed-from-default reset.
import { describe, it, expect } from 'vitest'
import { hostLine } from '@/web/woke/settings/update-check'
import { searchValue } from '@/web/woke/settings/search-values'
import { rowLabelOf } from '@/web/woke/settings/saved-mark'
import { onOffText, resetTo } from '@/web/woke/ui/setting-reset'
import type { Config } from '@/web/Config'

describe('hostLine', () => {
  const now = 1_000_000_000
  it('says what the updater last found', () => {
    expect(hostLine({ state: 'initial' }, now)).toBeNull()
    expect(hostLine({ state: 'update-not-available', checkedAt: now - 2 * 60_000 }, now)?.text).toBe('Up to date · checked 2 min ago')
    expect(hostLine({ state: 'update-not-available', checkedAt: now }, now)?.text).toBe('Up to date · checked just now')
    expect(hostLine({ state: 'update-available', version: '1.2.4', noDownloadReason: null }, now)?.text).toBe('Downloading 1.2.4')
    expect(hostLine({ state: 'update-available', version: '1.2.4', noDownloadReason: 'not-supported' }, now)?.link?.label).toBe('Download')
    expect(hostLine({ state: 'error', checkedAt: now }, now)?.tone).toBe('error')
  })
  it('offers Install now for a downloaded update, not while going back a version', () => {
    expect(hostLine({ state: 'update-downloaded', version: '1.2.4' }, now)).toMatchObject({ text: '1.2.4 ready', installNow: true })
    expect(hostLine({ state: 'update-downloaded', version: '1.2.4', blocked: true }, now)?.installNow).toBe(false)
  })
})

describe('searchValue', () => {
  const config = (): Config => {
    // The parts of the saved settings these labels read.
    return { leagueId: 'Runes of Aldur', language: 'en', accountName: '', woke: { poe2: { leagueId: 'Rise of the Abyssal' } } } as unknown as Config
  }
  it('PoE 1: the league, chaos, the language', () => {
    const c = config()
    expect(searchValue(c, 'League', 'poe1')).toBe('Runes of Aldur')
    expect(searchValue(c, 'Prices in', 'poe1')).toBe('Chaos')
    expect(searchValue(c, 'Game language', 'poe1')).toBe('English')
    expect(searchValue(c, 'Private league', 'poe1')).toBeNull()
    c.leagueId = 'Mine (PL123)'
    expect(searchValue(c, 'Private league', 'poe1')).toBe('Mine (PL123)')
  })
  it('PoE 2: its own league, exalts', () => {
    const c = config()
    expect(searchValue(c, 'League', 'poe2')).toBe('Rise of the Abyssal')
    expect(searchValue(c, 'Prices in', 'poe2')).toBe('Exalted')
    expect(searchValue(c, 'Game language', 'poe2')).toBe('English')
  })
  it('no value for a label it doesn\'t know', () => {
    expect(searchValue(config(), 'Watchlist', 'poe1')).toBeNull()
  })
})

describe('resetTo', () => {
  it('null at the default; otherwise the default and a way back', () => {
    let v = 100
    expect(resetTo(v, 100, x => { v = x })).toBeNull()
    v = 110
    const r = resetTo(v, 100, x => { v = x }, x => `${x}%`)!
    expect(r.text).toBe('100%')
    r.apply()
    expect(v).toBe(100)
    expect(resetTo(false, true, () => {}, onOffText)?.text).toBe('On')
  })
})

describe('rowLabelOf', () => {
  it('names a setting row, then a hotkey row', () => {
    const row = (dataset: Record<string, string>) => ({ dataset, textContent: 'ignored' }) as unknown as Element
    expect(rowLabelOf(row({ setting: 'Panel opacity' }))).toBe('Panel opacity')
    expect(rowLabelOf(row({ hotkeyLabel: 'Chat: /exit' }))).toBe('Chat: /exit')
  })
})
