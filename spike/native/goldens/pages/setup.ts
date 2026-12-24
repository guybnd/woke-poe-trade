import { execFileSync } from 'child_process'
import path from 'path'

export default function setup () {
  execFileSync(process.execPath, [path.join(__dirname, 'bridge.mjs')], { stdio: 'inherit' })
}
