import { describe, expect, it } from 'vitest'
import { clickWhilePlaying } from '@/web/woke/dock/click'
import { noticeAction, withButton } from '@/web/woke/loot-filter/notices'
import { moduleSettingsPage } from '@/web/woke/tab-bar/tools'

describe('clicking a dock icon while playing', () => {
  const run = () => {}

  it('opens the full window when the icon has one', () => {
    expect(clickWhilePlaying({ wmId: 3 }, undefined)).toBe('window')
    expect(clickWhilePlaying({ wmId: 0 }, true)).toBe('window')
  })

  it('opens the card when there is no window', () => {
    expect(clickWhilePlaying({}, undefined)).toBe('card')
  })

  it('keeps an icon\'s own click action', () => {
    expect(clickWhilePlaying({ wmId: 3, gameClick: run }, undefined)).toBe('game')
  })

  it('opens the card first with hover cards off, the only way to reach it', () => {
    expect(clickWhilePlaying({ wmId: 3 }, false)).toBe('card')
    expect(clickWhilePlaying({ wmId: 3, gameClick: run }, false)).toBe('card')
  })
})

describe('the loot filter card button', () => {
  const notice = (id: string, value: string | number = 1) => ({ id, value, text: '' })

  it('counts the price moves', () => {
    expect(noticeAction(notice('prices', 42))).toBe('Review 42 moves')
    expect(noticeAction(notice('prices', 1))).toBe('Review 1 move')
  })

  it('says where each notice goes', () => {
    expect(noticeAction(notice('failed'))).toBe('Fix it')
    expect(noticeAction(notice('failed', 3))).toBe('Fix them')
    expect(noticeAction(notice('wrong'))).toBe('Open editor')
  })

  it('has no button for the safety net, which has no page, or for a note with its own', () => {
    const all = ['safety', 'net-prices', 'prices-file', 'noapp', 'prices', 'wrong'].map(id => notice(id))
    expect(withButton(all).map(n => n.id)).toEqual(['prices', 'wrong'])
    expect(withButton([{ ...notice('update-waits'), passing: true }])).toEqual([])
  })
})

describe("a dock-only tool's Settings page", () => {
  const name = (wmType: string) => ({ 'woke-session-analytics': 'Sessions', 'woke-campaign': 'Campaign' } as Record<string, string>)[wmType] ?? wmType

  it("is the tool's own page, as the rail and What's new open it", () => {
    expect(moduleSettingsPage('woke-session-analytics', name)).toBe('Sessions')
    expect(moduleSettingsPage('woke-campaign', name)).toBe('Campaign & run timer')
  })
})
