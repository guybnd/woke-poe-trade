// The build keeps only the icons our own code names (scripts/postcss-used-icons.cjs).
// A window title can name any of them ("{icon=fa-dragon} Maps"): then the whole set loads.
const OURS = ['fa-cog', 'fa-search']

export function namesOwnIcon (icons: Array<string | undefined>): boolean {
  return icons.some(icon => icon && !OURS.includes(icon))
}

export async function loadAllIcons (): Promise<void> {
  await import('@fortawesome/fontawesome-free/css/all.min.css')
}
