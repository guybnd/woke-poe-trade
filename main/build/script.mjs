// @ts-check
import child_process from 'child_process'
import electron from 'electron'
import esbuild from 'esbuild'
import fs from 'fs'

const isDev = !process.argv.includes('--prod')

const electronRunner = (() => {
  /** @type {child_process.ChildProcess | null} */
  let handle = null
  return {
    restart () {
      console.info('Restarting Electron process.')

      if (handle) handle.kill()
      // woke: extra Electron flags from scripts/woke-dev.ps1 (the debug port).
      const args = [...(process.env.WOKE_ELECTRON_ARGS ?? '').split(' ').filter(Boolean), '.']
      if (process.platform === 'linux') {
        args.unshift('--ozone-platform', 'x11')
      }
      handle = child_process.spawn(String(electron), args, {
        stdio: 'inherit'
      })
    }
  }
})()

// npm packages esbuild bundles into the app, for build/notices.mjs (licence texts).
/** @type {Set<string>} */
const bundled = new Set()
/** @param {import('esbuild').Metafile | undefined} meta */
function notePackages (meta) {
  for (const input of Object.keys(meta?.inputs ?? {})) {
    // The innermost package folder, e.g. node_modules/a/node_modules/b.
    const m = /^(.*node_modules\/(?:@[^/]+\/)?[^/]+)\//.exec(input.replace(/\\/g, '/'))
    if (m) bundled.add(m[1])
  }
}

const visionBuild = await esbuild.build({
  metafile: true,
  entryPoints: ['src/vision/link-worker.ts'],
  bundle: true,
  platform: 'node',
  outfile: 'dist/vision.js'
})
notePackages(visionBuild.metafile)

// Reads pasted pictures of a tree off the main thread (woke/tree-overlay.ts).
notePackages((await esbuild.build({
  metafile: true,
  entryPoints: ['src/woke/picture-worker.ts'],
  bundle: true,
  minify: !isDev,
  platform: 'node',
  outfile: 'dist/picture.js'
})).metafile)

const mainContext = await esbuild.context({
  metafile: true,
  entryPoints: ['src/main.ts'],
  bundle: true,
  minify: !isDev,
  platform: 'node',
  external: ['electron', 'uiohook-napi', 'electron-overlay-window'],
  outfile: 'dist/main.js',
  define: {
    'process.env.VITE_DEV_SERVER_URL': (isDev) ? '"http://localhost:5173"' : 'null'
  },
  plugins: (isDev) ? [{
    name: 'electron-runner',
    setup (build) {
      build.onEnd((result) => {
        if (!result.errors.length) electronRunner.restart()
      })
    }
  }] : []
})

if (isDev) {
  await mainContext.watch()
} else {
  notePackages((await mainContext.rebuild()).metafile)
  mainContext.dispose()
  fs.writeFileSync('dist/bundled-packages.json', JSON.stringify([...bundled].sort(), null, 1))
}
