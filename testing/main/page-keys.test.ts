// main/src/host-files/page-keys.ts: only the app's own windows and a browser
// opened by a link from the app are let in.
import { describe, it, expect, afterEach, vi } from 'vitest'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { OPEN_PATH, PageKeys } from '../../main/src/host-files/page-keys'

const codeOf = (link: string) => link.split(OPEN_PATH)[1]
const cookieOf = (line: string | null) => line!.split(';')[0]

afterEach(() => { vi.useRealTimers() })

describe('page keys', () => {
  it('knows the app\'s windows, and nobody without a cookie', () => {
    const keys = new PageKeys()
    const { name, value } = keys.appCookie(8585)
    expect(keys.who(`a=b; ${name}=${value}`, 8585)).toBe('app')
    expect(keys.who(`${name}=${value}`, 8586)).toBeNull()
    expect(keys.who(`${name}=x${value.slice(1)}y`, 8585)).toBeNull()
    expect(keys.who('woke-tab-8585=', 8585)).toBeNull()
    expect(keys.who('woke-tab-8585=null', 8585)).toBeNull()
    expect(keys.who(undefined, 8585)).toBeNull()
  })

  it('a link lets a browser in once, for ten minutes', () => {
    vi.useFakeTimers()
    const keys = new PageKeys()
    const link = keys.link('woke.localhost:8585', true)
    expect(link).toMatch(/^http:\/\/woke\.localhost:8585\/open\?code=[\w-]{43}$/)
    expect(keys.trade('nope', 8585)).toBeNull()
    const line = keys.trade(codeOf(link), 8585)
    expect(line).toContain('HttpOnly; SameSite=Strict')
    expect(keys.who(cookieOf(line), 8585)).toBe('tab')
    // Used: good for a moment more, for a browser that loads it twice.
    expect(keys.trade(codeOf(link), 8585)).toBe(line)
    vi.advanceTimersByTime(11_000)
    expect(keys.trade(codeOf(link), 8585)).toBeNull()
    const late = keys.link('woke.localhost:8585', true)
    vi.advanceTimersByTime(10 * 60_000)
    expect(keys.trade(codeOf(late), 8585)).toBeNull()
  })

  it('with --listen another device stays in after a restart', () => {
    const file = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'woke-keys-')), 'browser-tab.key')
    const keys = new PageKeys(file)
    expect(fs.existsSync(file)).toBe(false)
    const cookie = cookieOf(keys.trade(codeOf(keys.link('192.168.1.5:8585', false)), 8585))
    expect(new PageKeys(file).who(cookie, 8585)).toBe('tab')
    fs.writeFileSync(file, '')
    expect(new PageKeys(file).who('woke-tab-8585=', 8585)).toBeNull()
    fs.rmSync(path.dirname(file), { recursive: true })
  })
})
