// The app's log. It lives in memory only: the pages show it (Settings, Report
// an issue), and one that opens later is sent everything kept so far.
import type { ServerEvents } from './server'

// Logs last as long as the app does, so they can't grow for ever.
const MAX_HISTORY = 256 * 1024

export class Logger {
  history = ''

  constructor (private readonly server: ServerEvents) {}

  write (message: string) {
    const line = `[${new Date().toLocaleTimeString()}] ${message}\n`
    this.history += line
    if (this.history.length > MAX_HISTORY) {
      // Down to half, so it isn't cut at every line, and from a line's start.
      this.history = this.history.slice(this.history.indexOf('\n', this.history.length - MAX_HISTORY / 2) + 1)
    }
    this.server.sendEventTo('broadcast', { name: 'MAIN->CLIENT::log-entry', payload: { message: line } })
  }
}
