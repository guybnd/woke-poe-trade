// The settings as they go to the file: a popup is never recorded as open, or it
// would show again at the next start. Kept free of imports so tests can load it.
// A pinned price check (price-check/pin.ts) goes to disk as the plain closed
// window: a pin doesn't outlive the app.
// `openToo`: the native app keeps track of which windows are open by these
// saves, and starts with all of them shut.
export function configForDisk (config: { widgets: Array<{ wmType?: unknown, wmZorder: unknown, wmWants: unknown, wmFlags?: unknown }> }, openToo = false): string {
  return JSON.stringify({
    ...config,
    widgets: config.widgets.map(w => {
      if (w.wmType === 'price-check' && w.wmZorder !== 'exclusive') {
        const flags = Array.isArray(w.wmFlags) ? (w.wmFlags as string[]).filter(f => f !== 'hide-on-blur') : []
        return { ...w, wmWants: 'hide', wmZorder: 'exclusive', wmFlags: [...flags, 'hide-on-blur'] }
      }
      return !openToo && w.wmZorder === 'exclusive' && w.wmWants === 'show' ? { ...w, wmWants: 'hide' } : w
    })
  })
}
