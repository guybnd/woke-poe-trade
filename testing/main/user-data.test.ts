// The first start's settings (main/src/woke/user-data.ts): an Awakened PoE
// Trade install's are taken over only when this app can read them.
import { describe, it, expect, beforeEach, vi } from 'vitest'
import fs from 'fs'
import os from 'os'
import path from 'path'

let appData = ''
vi.mock('electron', () => ({
  app: { getPath: () => appData, setPath: () => {} }
}))
vi.mock('../../main/src/woke/wait-starter', () => ({}))

const config = (folder: string) => path.join(appData, folder, 'apt-data', 'config.json')
function write (folder: string, contents: object) {
  fs.mkdirSync(path.dirname(config(folder)), { recursive: true })
  fs.writeFileSync(config(folder), JSON.stringify(contents))
}
const start = async () => { vi.resetModules(); return (await import('../../main/src/woke/user-data')).migration }

describe('settings brought over on the first start', () => {
  beforeEach(() => { appData = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-user-data-')) })

  it('takes a current Awakened PoE Trade\'s settings', async () => {
    write('awakened-poe-trade', { configVersion: 18, widgets: [], overlayKey: 'F2' })
    expect(await start()).toBe('apt-settings')
    expect(JSON.parse(fs.readFileSync(config('woke-poe-trade'), 'utf8')).overlayKey).toBe('F2')
  })

  it('starts fresh from one too old to read, and leaves its file alone', async () => {
    write('awakened-poe-trade', { configVersion: 17, widgets: [] })
    expect(await start()).toBe('none')
    expect(fs.existsSync(config('woke-poe-trade'))).toBe(false)
    expect(fs.existsSync(config('awakened-poe-trade'))).toBe(true)
  })

  it('never touches settings of ours', async () => {
    write('awakened-poe-trade', { configVersion: 18, widgets: [] })
    write('woke-poe-trade', { configVersion: 18, widgets: [], overlayKey: 'F3' })
    expect(await start()).toBe('none')
    expect(JSON.parse(fs.readFileSync(config('woke-poe-trade'), 'utf8')).overlayKey).toBe('F3')
  })
})
