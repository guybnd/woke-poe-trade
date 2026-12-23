// The app's spare copies of the tree art (public/spare-tree, written by
// scripts/build-spare-tree.mjs), for when a sheet can't be downloaded.
import SHEETS from './spare-sheets.json'

const spares = new Set(SHEETS)

export const SPARE_TREE = `${import.meta.env.BASE_URL}spare-tree/`

// The spare for a sheet's address, or null. Only for the same version (the
// part after the "?"): another version's art sits in other places.
export function spareSheet (url: string): string | null {
  const file = url.split('/').pop() ?? ''
  return spares.has(file) ? `${SPARE_TREE}assets/${file.split('?')[0]}` : null
}
