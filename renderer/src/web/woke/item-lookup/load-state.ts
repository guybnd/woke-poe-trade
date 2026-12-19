// How far a lookup tab's page has got (polish round 2, pick A): a thin gold
// bar while it loads, grey text-shaped bars until it first shows, and a card
// with Try again when it fails. Fed by the Electron webview's load events.

export interface LoadState {
  phase: 'idle' | 'loading' | 'loaded' | 'failed'
  // The page has shown at least once since its last failure: later loads (a
  // link clicked on the site) keep it in view under the bar, with no grey bars.
  painted: boolean
}

export const IDLE_LOAD: LoadState = { phase: 'idle', painted: false }

export type LoadEvent =
  { type: 'start' } |
  { type: 'stop' } |
  { type: 'finish' } |
  // dom-ready: the page's text is there, though images and ads still load, so
  // the grey bars drop while the gold bar keeps running.
  { type: 'ready' } |
  // did-fail-load: errorCode -3 is a load that was cut short by another one
  // (a redirect, a click), not a failure; a frame inside the page failing
  // leaves the page itself fine.
  { type: 'fail', errorCode: number, isMainFrame: boolean }

export const ABORTED = -3

export function nextLoad (s: LoadState, e: LoadEvent): LoadState {
  switch (e.type) {
    case 'start':
      return { phase: 'loading', painted: s.phase === 'failed' ? false : s.painted }
    case 'ready':
      return s.phase === 'loading' ? { phase: 'loading', painted: true } : s
    case 'finish':
      return s.phase === 'failed' ? s : { phase: 'loaded', painted: true }
    case 'stop':
      return s.phase === 'failed' ? s : { phase: s.phase === 'idle' ? 'idle' : 'loaded', painted: s.phase === 'idle' ? s.painted : true }
    case 'fail':
      if (e.errorCode === ABORTED || !e.isMainFrame) return s
      return { phase: 'failed', painted: false }
  }
}

export const isLoading = (s: LoadState) => s.phase === 'loading'
export const showPlaceholder = (s: LoadState) => s.phase === 'loading' && !s.painted
export const isFailed = (s: LoadState) => s.phase === 'failed'
