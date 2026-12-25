// Whether this page runs in the native app, and what that app draws over the
// game itself, so the page doesn't. Its page script sets the list
// (spike/native/crates/pages/src/shim.js); today's app has none.
const list = () => (globalThis as { wokeNative?: string[] }).wokeNative

export function inNativeApp (): boolean {
  return list() != null
}
export function drawnNatively (part: string): boolean {
  return list()?.includes(part) ?? false
}
// These two still do work of their own on the page, with the window drawn there.
const STAYS = ['menu', 'price-check', 'woke-loot-filter']
/** A tool whose window, data and settings are all the app's: nothing of it runs here. */
export function windowIsNative (wmType: string): boolean {
  return !STAYS.includes(wmType) && drawnNatively(wmType)
}
/** One of those that has the overlay to itself while it's open: every window of the page is out of sight. */
export function windowIsAlone (wmType: string): boolean {
  return windowIsNative(wmType) && ((globalThis as { wokeAlone?: string[] }).wokeAlone?.includes(wmType) ?? false)
}
/** The app shows its browser window for a tool the page opens by itself. */
export function tellOpened (id: number, kind: string): void {
  (window as { wokeTell?: (what: object) => void }).wokeTell?.({ opened: { id, kind } })
}
/** A box outside every tool, while it's up: the app shows its browser window for
 *  it with no tool open. */
const boxes = new Set<string>()
export function tellBox (name: string, on: boolean): void {
  const was = boxes.size > 0
  if (on) boxes.add(name)
  else boxes.delete(name)
  const any = boxes.size > 0
  if (any !== was) (window as { wokeTell?: (what: object) => void }).wokeTell?.({ box: any })
}
/** A box to pick a file opens: with the game in front, the app says how to come back. */
export function tellFilePick (): void {
  (window as { wokeTell?: (what: object) => void }).wokeTell?.({ pickedFile: true })
}
/** What was heard so far (heard.ts), for the page after this one: the app keeps
 *  it when the browser itself ends, and says when the app started. */
export function tellHeard (heard: string): void {
  (window as { wokeTell?: (what: object) => void }).wokeTell?.({ heard })
}
export function heardBefore (): string | undefined {
  return (globalThis as { wokeHeard?: string }).wokeHeard
}
/** An item's page on another site, where Item info's window is the app's. `right`: on that half of the screen. */
export function lookupNatively (site: string, item: { name: string, refName: string, text: string, craft: boolean }, right?: boolean): boolean {
  const ours = windowIsNative('item-check')
  if (ours) (window as { wokeTell?: (what: object) => void }).wokeTell?.({ lookup: site, item, right })
  return ours
}
/** The page opens a window that is all the app's. `to`: at a place in it. */
export function openNatively (id: number, wmType: string, to?: object): void {
  (window as { wokeTell?: (what: object) => void }).wokeTell?.({ open: wmType, id, to })
}
// What's new's Show me on a window the native app draws: the app opens it on
// the spot. False: the page's own window does.
export function showMeNatively (wmType: string, spot?: string, tab?: string, id?: number): boolean {
  if (!list()?.includes(wmType)) return false
  const app = (window as { chrome?: { webview?: { postMessage: (text: string) => void } } }).chrome?.webview
  app?.postMessage('!' + JSON.stringify({ showMe: wmType, spot, tab, id }))
  return app != null
}
// Something you saved in a tool that is all the app's, picked in Ctrl+Space: it opens there.
export function openSavedNatively (wmType: string, saved: string, id?: number): boolean {
  if (!windowIsNative(wmType)) return false
  const app = (window as { chrome?: { webview?: { postMessage: (text: string) => void } } }).chrome?.webview
  app?.postMessage('!' + JSON.stringify({ showMe: wmType, saved, id }))
  return app != null
}
/** Opens Ctrl+Space on these words, where the app draws it. False: the page's own does. */
export function searchNatively (wmType: string, query: string, typed: boolean): boolean {
  if (!windowIsNative(wmType)) return false
  const app = (window as { wokeTell?: (what: object) => void }).wokeTell
  app?.({ search: query, typed })
  return app != null
}
// Ctrl+Space's loot filter commands: the native app steps the filter it draws.
export function filterKeyNatively (what: 'stricter' | 'looser' | 'reload'): boolean {
  if (!drawnNatively('woke-loot-filter')) return false
  const app = (window as { chrome?: { webview?: { postMessage: (text: string) => void } } }).chrome?.webview
  app?.postMessage('!' + JSON.stringify({ filterKey: what }))
  return app != null
}
// Ctrl+Space's row for a tool's hotkey, where that tool is all the app's.
export function toolKeyNatively (wmType: string, target: string): boolean {
  if (!windowIsNative(wmType)) return false
  const app = (window as { chrome?: { webview?: { postMessage: (text: string) => void } } }).chrome?.webview
  app?.postMessage('!' + JSON.stringify({ toolKey: target }))
  return app != null
}
// Ctrl+Space in PoE 2: what the filter it draws does with these items, by key.
// It answers with a 'loot-filter-takes' event, or not at all without a filter.
export function askFilterTakes (items: Record<string, object>): void {
  (window as { wokeTell?: (what: object) => void }).wokeTell?.({ filterTakes: items })
}
