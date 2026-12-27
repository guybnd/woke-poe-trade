// The old app's two native addons are gone with it. What is left here is our own
// code over them, which the page tests run on the fake game's stand-in
// (testing/fake-host/stubs/native-addon.ts).
export type AddonName = 'overlay-window' | 'uiohook'

export function loadAddon<Addon> (name: AddonName): Addon {
  throw new Error(`The ${name} addon went with the old app: only the tests' stand-in is left`)
}
