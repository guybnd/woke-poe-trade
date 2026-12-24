// Whether this page runs in the native app, and what that app draws over the
// game itself, so the page doesn't. Its page script sets the list
// (spike/native/crates/pages/src/shim.js); today's app has none.
const list = () => (window as { wokeNative?: string[] }).wokeNative

export function inNativeApp (): boolean {
  return list() != null
}
export function drawnNatively (part: 'big-hit' | 'notices' | 'scan-marks' | 'tree-marks'): boolean {
  return list()?.includes(part) ?? false
}
/** The app shows its browser window for a tool the page opens by itself. */
export function tellOpened (id: number, kind: string): void {
  (window as { wokeTell?: (what: object) => void }).wokeTell?.({ opened: { id, kind } })
}
