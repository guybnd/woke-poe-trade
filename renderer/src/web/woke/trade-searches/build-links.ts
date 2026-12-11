// PoB builds' Trades tab links a build to a trade search folder
// (PobBuildsWidget.tradeFolders, build path -> folder). When a folder moves or
// is renamed, the links follow. Both games: at startup the PoB builds window's
// top-level fields are this game's (pob-builds/game-fields.ts), as is the
// trade search list being edited, so the other game's links are never touched.
import { isUnder, movedPath } from '../shared/saved-tree'
import { POB_BUILDS_TYPE } from '../pob-builds/widget'
import type { PobBuildsWidget } from '../pob-builds/widget'

export function moveBuildFolderLinks (widgets: ReadonlyArray<{ wmType: string }>, from: string, to: string): void {
  for (const w of widgets) {
    if (w.wmType !== POB_BUILDS_TYPE) continue
    const links = (w as PobBuildsWidget).tradeFolders
    if (links && Object.values(links).some(f => isUnder(f, from))) {
      (w as PobBuildsWidget).tradeFolders = Object.fromEntries(Object.entries(links).map(([rel, f]) => [rel, movedPath(f, from, to)]))
    }
  }
}
