// Who may use the app's local server: its own windows, and a browser tab the
// app opened itself (tray › Open in Browser, or a link made for another device
// with --listen). Each shows a key, in a cookie no page can read.
//
// The app's windows get theirs before they load. A tab gets one for the code
// in its link, and there is no tab key at all until such a link is made.
import { randomBytes, timingSafeEqual } from 'crypto'
import fs from 'fs'
import path from 'path'

// Long enough to pass a link on to a phone.
const CODE_LASTS_MS = 10 * 60_000
// This PC's own link is used at once, though a browser may load it twice.
const USED_CODE_LASTS_MS = 10_000
export const OPEN_PATH = '/open?code='

const secret = () => randomBytes(32).toString('base64url')

function same (a: string, b: string): boolean {
  const [x, y] = [Buffer.from(a), Buffer.from(b)]
  return x.length === y.length && timingSafeEqual(x, y)
}

function cookiesOf (header: string | undefined): Array<[string, string]> {
  return (header ?? '').split(';').map((part) => {
    const at = part.indexOf('=')
    return [part.slice(0, at).trim(), part.slice(at + 1).trim()]
  })
}

export class PageKeys {
  private readonly app = secret()
  private tab: string | null = null
  private codes: Array<{ code: string, until: number, near: boolean }> = []

  // keptIn: the tab key's file, for devices that come back (--listen).
  constructor (private readonly keptIn: string | null = null) {
    if (!keptIn) return
    try {
      const kept = fs.readFileSync(keptIn, 'utf8')
      if (/^[\w-]{43}$/.test(kept)) this.tab = kept
    } catch {}
  }

  // A cookie goes to every port of a host, so its name says which one it's for.
  appCookie (port: number) { return { name: `woke-app-${port}`, value: this.app } }

  private tabKey (): string {
    if (!this.tab) {
      this.tab = secret()
      if (this.keptIn) {
        fs.mkdirSync(path.dirname(this.keptIn), { recursive: true })
        fs.writeFileSync(this.keptIn, this.tab, { mode: 0o600 })
      }
    }
    return this.tab
  }

  // near: for this PC, not for another device.
  link (host: string, near: boolean): string {
    this.tabKey()
    const code = secret()
    this.codes = this.codes.filter(c => Date.now() < c.until)
    this.codes.push({ code, until: Date.now() + CODE_LASTS_MS, near })
    return `http://${host}${OPEN_PATH}${code}`
  }

  // The Set-Cookie line for a link's code, null for one that isn't good.
  trade (code: string, port: number): string | null {
    const now = Date.now()
    const found = this.codes.find(c => now < c.until && same(c.code, code))
    if (!found || !this.tab) return null
    if (found.near) found.until = Math.min(found.until, now + USED_CODE_LASTS_MS)
    return `woke-tab-${port}=${this.tab}; Path=/; HttpOnly; SameSite=Strict${this.keptIn ? '; Max-Age=31536000' : ''}`
  }

  who (cookies: string | undefined, port: number): 'app' | 'tab' | null {
    const all = cookiesOf(cookies)
    if (all.some(([name, value]) => name === `woke-app-${port}` && same(value, this.app))) return 'app'
    const tab = this.tab
    if (tab && all.some(([name, value]) => name === `woke-tab-${port}` && same(value, tab))) return 'tab'
    return null
  }
}
