// Whether this start draws with the graphics card (Settings › Install,
// main/src/woke/app-prefs.ts gpuDrawing). Without it, the motions that run on
// the browser's layers (a tab page sliding in, the tab bar's lit line gliding,
// the faint rows fading in while a window fills) are skipped. Each one makes
// the browser regroup the page's layers as it starts and again as it stops,
// and without the graphics card every regroup redraws the whole screen: a page
// swap in the loot filter drew 8 to 10 full 2560x1440 frames and felt like
// 20 fps (Guy, 23 Dec). theme.css, controls.css and motion.ts read the mark.
import { Host } from '@/web/background/IPC'
import { hostRequest } from '../shared/host'

/** Marks the page :root[data-woke-draw="cpu"] when the graphics card is off. */
export async function loadDrawMode (): Promise<void> {
  if (!Host.isElectron) return
  try {
    const r = await hostRequest('draw-mode', null, 5000)
    if (r.gpu) delete document.documentElement.dataset.wokeDraw
    else document.documentElement.dataset.wokeDraw = 'cpu'
  } catch {}
}
