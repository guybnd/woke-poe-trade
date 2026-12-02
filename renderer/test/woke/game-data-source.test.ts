// scripts/game-data/source.mjs: launch-day mode, where the game data builds
// read a local Steam install. The patch server replies are real captures
// (2026-12-03) from each game's patch server.
import { describe, expect, it } from 'vitest'
import * as source from '../../../scripts/game-data/source.mjs'

// Plain JS build script: its inferred types are too narrow for these checks.
const { parsePatchReply, parseLibraryFolders, acfValue, wantsSteam, versionGame } = source as any

const POE1_REPLY = 'AgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACJoAHQAdABwAHMAOgAvAC8AcABhAHQAYwBoAC4AcABvAGUAYwBkAG4ALgBjAG8AbQAvADMALgAzADAALgAwAC4ANgAvAAAiaAB0AHQAcABzADoALwAvAHAAYQB0AGMAaAAuAHAAbwBlAGMAZABuAC4AYwBvAG0ALwAzAC4AMwAwAC4AMAAuADYALwA='
const POE2_REPLY = 'AgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACdoAHQAdABwAHMAOgAvAC8AcABhAHQAYwBoAC0AcABvAGUAMgAuAHAAbwBlAGMAZABuAC4AYwBvAG0ALwAwAC4ANQAuADUALgAxADAALwAAJ2gAdAB0AHAAcwA6AC8ALwBwAGEAdABjAGgALQBwAG8AZQAyAC4AcABvAGUAYwBkAG4ALgBjAG8AbQAvADAALgA1AC4ANQAuADEAMAAvAA=='

describe('patch server reply', () => {
  it('reads the live patch of each game', () => {
    expect(parsePatchReply(Buffer.from(POE1_REPLY, 'base64'))).toBe('3.30.0.6')
    expect(parsePatchReply(Buffer.from(POE2_REPLY, 'base64'))).toBe('0.5.5.10')
  })
  it('waits for the rest of a reply cut short', () => {
    const cut = Buffer.from(POE2_REPLY, 'base64').subarray(0, 60)
    expect(() => parsePatchReply(cut)).toThrow(/no patch folder/)
  })
  it('tells the games apart by patch number', () => {
    expect(versionGame('3.30.0.6')).toBe('poe1')
    expect(versionGame('0.5.5.10')).toBe('poe2')
    expect(versionGame('4.0.0.1')).toBe('poe2')
  })
})

describe('Steam install', () => {
  it('lists library folders from libraryfolders.vdf', () => {
    const vdf = '"libraryfolders"\n{\n\t"0"\n\t{\n\t\t"path"\t\t"C:\\\\Program Files (x86)\\\\Steam"\n\t\t"apps"\n\t\t{\n\t\t\t"228980"\t\t"1"\n\t\t}\n\t}\n\t"2"\n\t{\n\t\t"path"\t\t"F:\\\\SteamLibrary"\n\t}\n}\n'
    expect(parseLibraryFolders(vdf)).toEqual(['C:\\Program Files (x86)\\Steam', 'F:\\SteamLibrary'])
  })
  it('reads appmanifest values', () => {
    const acf = '"AppState"\n{\n\t"appid"\t\t"2694490"\n\t"StateFlags"\t\t"4"\n\t"buildid"\t\t"26744644"\n}'
    expect(acfValue(acf, 'StateFlags')).toBe('4')
    expect(acfValue(acf, 'buildid')).toBe('26744644')
    expect(acfValue(acf, 'missing')).toBeUndefined()
  })
})

describe('source choice', () => {
  it('a call\'s own steam option wins', () => {
    expect(wantsSteam({ steam: 'F:/x' }, {})).toEqual({ dir: 'F:/x' })
    expect(wantsSteam({ steam: true }, {})).toEqual({ dir: undefined })
  })
  it('GAME_DATA_SOURCE=steam switches every build at once', () => {
    expect(wantsSteam({}, { GAME_DATA_SOURCE: 'steam' })).toEqual({ dir: undefined })
    expect(wantsSteam({}, { GAME_DATA_SOURCE: ' Steam ' })).toEqual({ dir: undefined })
  })
  it('the CDN otherwise', () => {
    expect(wantsSteam({}, {})).toBeNull()
    expect(wantsSteam({}, { GAME_DATA_SOURCE: 'cdn' })).toBeNull()
  })
  it('a typo fails instead of quietly using the CDN', () => {
    expect(() => wantsSteam({}, { GAME_DATA_SOURCE: 'stema' })).toThrow(/use steam or cdn/)
  })
})
