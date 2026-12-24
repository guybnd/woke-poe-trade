/** The number for a window about to be added: one past the highest in use. */
export function nextWidgetId (widgets: ReadonlyArray<{ wmId?: number }>): number {
  return widgets.reduce((highest, w) => Math.max(highest, w.wmId!), 0) + 1
}
