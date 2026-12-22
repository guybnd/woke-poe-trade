// App preferences (main/src/woke/app-prefs.ts): graphics-card drawing is on by
// default from 1.330.10, unless the player chose otherwise.
import { describe, it, expect, beforeEach, vi } from 'vitest'
import fs from 'fs'
import os from 'os'
import path from 'path'

const prefsFile = () => path.join(process.env.WOKE_FAKE_USER_DATA!, 'apt-data', 'woke-app.json')
const write = (o: object) => { fs.mkdirSync(path.dirname(prefsFile()), { recursive: true }); fs.writeFileSync(prefsFile(), JSON.stringify(o)) }
const load = async () => { vi.resetModules(); return await import('../../main/src/woke/app-prefs') }

describe('graphics-card drawing default', () => {
  beforeEach(() => {
    process.env.WOKE_FAKE_USER_DATA = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-prefs-'))
  })

  it('is off for a fresh install', async () => {
    expect((await load()).appPrefs().gpuDrawing).toBe(false)
  })

  it('turns off for a file that only holds an old default, either one', async () => {
    write({ autoUpdate: true, gpuDrawing: true })
    expect((await load()).appPrefs().gpuDrawing).toBe(false)
    write({ autoUpdate: true, gpuDrawing: false })
    expect((await load()).appPrefs().gpuDrawing).toBe(false)
  })

  it('keeps on for a player who turned it on', async () => {
    write({ gpuDrawing: true, gpuDrawingChosen: true })
    expect((await load()).appPrefs().gpuDrawing).toBe(true)
  })

  it('keeps a choice the player made, across starts', async () => {
    const first = await load()
    first.setAppPrefs({ gpuDrawing: false })
    first.setAppPrefs({ autoUpdate: false })
    const again = await load()
    expect(again.appPrefs().gpuDrawing).toBe(false)
    again.setAppPrefs({ gpuDrawing: true })
    expect((await load()).appPrefs().gpuDrawing).toBe(true)
  })
})

describe('PoE 2 stash sync left-out list default', () => {
  beforeEach(() => {
    process.env.WOKE_FAKE_USER_DATA = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-prefs-'))
  })

  it('leaves out rare and magic gear on a fresh install', async () => {
    expect((await load()).appPrefs().poe2StashExclude).toEqual(['nonunique'])
  })

  it('gives an older file that saved the old empty default the new one', async () => {
    write({ poe2StashSync: true, poe2StashExclude: [] })
    expect((await load()).appPrefs().poe2StashExclude).toEqual(['nonunique'])
  })

  it('keeps a list the player picked before the default existed', async () => {
    write({ poe2StashExclude: ['weapon', 'armour', 'gem'] })
    const p = await load()
    expect(p.appPrefs().poe2StashExclude).toEqual(['weapon', 'armour', 'gem'])
    expect(p.appPrefs().poe2StashExcludeChosen).toBe(true)
  })

  it('a later save of another pref keeps the list the default, not a choice', async () => {
    const first = await load()
    first.setAppPrefs({ autoUpdate: false })
    const again = await load()
    expect(again.appPrefs().poe2StashExclude).toEqual(['nonunique'])
    expect(again.appPrefs().poe2StashExcludeChosen).toBe(false)
  })

  it('keeps an empty list once the player cleared it, across starts', async () => {
    const first = await load()
    first.setAppPrefs({ poe2StashExclude: [] })
    expect((await load()).appPrefs().poe2StashExclude).toEqual([])
  })
})
