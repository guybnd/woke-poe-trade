// Builds the fake app that talks to the native test host, before each run.
import path from 'path'
import { createRequire } from 'module'
import { fileURLToPath } from 'url'

const here = path.dirname(fileURLToPath(import.meta.url))
const repo = path.join(here, '../../../..')
const esbuild = createRequire(path.join(repo, 'testing/package.json'))('esbuild')

const fake = path.join(repo, 'testing/fake-host')
const stub = (name) => path.join(fake, 'stubs', name)
await esbuild.build({
  entryPoints: [path.join(here, 'bridge.ts')], bundle: true, platform: 'node', format: 'cjs', target: 'node20',
  outfile: path.join(fake, 'dist/fake-app.cjs'),
  nodePaths: [path.join(repo, 'main/node_modules'), path.join(repo, 'testing/node_modules')],
  plugins: [{
    name: 'stubs',
    setup (build) {
      build.onResolve({ filter: /^electron$/ }, () => ({ path: stub('electron.ts') }))
      build.onResolve({ filter: /\/native\/overlay-window$/ }, () => ({ path: stub('overlay-window.ts') }))
      build.onResolve({ filter: /^\.\.\/addon$/ }, () => ({ path: stub('native-addon.ts') }))
    }
  }],
  banner: { js: "Object.defineProperty(process, 'platform', { value: 'win32' });" },
  sourcemap: 'inline', logLevel: 'warning'
})
