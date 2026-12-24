// Today's code as one file: bundle.mjs <out>
import { createRequire } from 'module'
import { fileURLToPath } from 'url'
import path from 'path'
const at = (p) => fileURLToPath(new URL(p, import.meta.url))
const { build } = createRequire(at('../../../../main/package.json'))('esbuild')
const woke = path.normalize(at('../../../../main/src/woke/'))
await build({
  entryPoints: [at('today.ts')], bundle: true, platform: 'node', format: 'cjs', logLevel: 'warning', outfile: process.argv[2],
  define: { 'process.env.VITE_DEV_SERVER_URL': 'undefined' },
  alias: { electron: at('electron.ts'), ws: at('ws.ts') },
  // Only setup.ts's own messages, not every part of the app.
  plugins: [{ name: 'index', setup (b) { b.onResolve({ filter: /^\.\/index$/ }, (a) => path.normalize(a.resolveDir + path.sep) === woke ? { path: at('index-stub.ts') } : undefined) } }]
})
