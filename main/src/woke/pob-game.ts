// Path of Building per game: PoE 2 has its own PoB (Path of Building
// Community (PoE2)) with its own folders, exe, pob2:// link and root element.
// Everything else (build files' layout, Settings.xml's <Mode>) is the same.
import { activeGame, type Game } from './game'

export interface PobFlavour {
  // Under Documents: PoB's user folder (Settings.xml, Builds).
  docsFolder: string
  // Under %APPDATA% / Program Files: where the installer puts PoB.
  appFolder: string
  exe: string
  // The link scheme PoB registers for itself.
  protocol: string
  // Build files' and Settings.xml's root element.
  root: string
  // The tree version a live build falls back to with no PoB found.
  fallbackTree: string
}

export const POB_FLAVOURS: Record<Game, PobFlavour> = {
  poe1: { docsFolder: 'Path of Building', appFolder: 'Path of Building Community', exe: 'Path of Building.exe', protocol: 'pob', root: 'PathOfBuilding', fallbackTree: '3_29' },
  poe2: { docsFolder: 'Path of Building (PoE2)', appFolder: 'Path of Building Community (PoE2)', exe: 'Path of Building-PoE2.exe', protocol: 'pob2', root: 'PathOfBuilding2', fallbackTree: '1_0' }
}

export const pobFlavour = (game: Game = activeGame()): PobFlavour => POB_FLAVOURS[game]

// The root element exactly ("<PathOfBuilding" also starts "<PathOfBuilding2").
export const rootTagRe = (f: PobFlavour = pobFlavour()) => new RegExp(`<${f.root}(?=[\\s>/])`)
