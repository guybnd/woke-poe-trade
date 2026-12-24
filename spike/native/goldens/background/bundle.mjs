// Today's code as one file: bundle.mjs <today.ts | signed-today.ts> <out>
import { createRequire } from 'module'
import { fileURLToPath } from 'url'
const at = (p) => fileURLToPath(new URL(p, import.meta.url))
const { buildSync } = createRequire(at('../../../../main/package.json'))('esbuild')
const [entry, outfile] = process.argv.slice(2)
buildSync({
  entryPoints: [at(entry)], bundle: true, platform: 'node', logLevel: 'warning', outfile,
  // The signed-in parts get a site that the comparison answers for.
  alias: { electron: at(entry === 'today.ts' ? '../../../../testing/fake-host/stubs/electron.ts' : 'electron-site.ts') }
})
