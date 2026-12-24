// Today's code as one file: bundle.mjs <out>
import { createRequire } from 'module'
import { fileURLToPath } from 'url'
const at = (p) => fileURLToPath(new URL(p, import.meta.url))
const { buildSync } = createRequire(at('../../../../main/package.json'))('esbuild')
buildSync({
  entryPoints: [at('today.ts')], bundle: true, platform: 'node', logLevel: 'warning', outfile: process.argv[2],
  alias: { electron: at('../../../../testing/fake-host/stubs/electron.ts') }
})
