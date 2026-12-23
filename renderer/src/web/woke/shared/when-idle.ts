// On its own: perf.ts starts its probes when it loads, which needs a browser window.

// Runs `fn` when the overlay is idle (or after `timeout` ms at the latest),
// so background work doesn't land in the middle of a price check.
export function whenIdle (fn: () => void, timeout = 5000): void {
  if (typeof requestIdleCallback === 'function') {
    requestIdleCallback(() => fn(), { timeout })
  } else {
    setTimeout(fn, 50)
  }
}
