// The Windows app id (main/src/woke/app-id.ts): the installed app runs under
// its shortcut's id so a Start or taskbar pin survives updates. Not game
// specific: the same for PoE 1 and PoE 2.
import fs from 'fs'
import path from 'path'
import { describe, it, expect } from 'vitest'
import { APP_ID, DEV_APP_ID, appUserModelId } from '../../main/src/woke/app-id'

describe('app id', () => {
  it('matches the appId the installer stamps on the shortcuts', () => {
    const yml = fs.readFileSync(path.join(__dirname, '../../main/electron-builder.yml'), 'utf8')
    const appId = /^appId:\s*"?([^"\s]+)"?\s*$/m.exec(yml)?.[1]
    expect(appId).toBe(APP_ID)
  })

  it('the installed app runs under the shortcut\'s id', () => {
    expect(appUserModelId({ platform: 'win32', packaged: true, portable: false })).toBe(APP_ID)
  })

  it('a dev run gets its own id, so it never takes over the installed pin', () => {
    expect(appUserModelId({ platform: 'win32', packaged: false, portable: false })).toBe(DEV_APP_ID)
    expect(DEV_APP_ID).not.toBe(APP_ID)
  })

  it('the portable exe has no shortcut to match: Windows\' default', () => {
    expect(appUserModelId({ platform: 'win32', packaged: true, portable: true })).toBeNull()
  })

  it('sets nothing off Windows', () => {
    expect(appUserModelId({ platform: 'linux', packaged: true, portable: false })).toBeNull()
  })
})
