// poe.ninja's names for PoE 1 gems it lists apart from the plain gem:
// - an imbued gem by its gem and support, in the ImbuedGem list
//   ("Boneshatter" / "Cast On Critical Strike"), with no level or quality;
// - a Vaal transfigured gem as "Vaal Ice Nova (Ice Nova of Frostbolts)", with
//   the usual level/quality variant ("21/20c").
// The price check reads them off the parsed gem (getDetailsId.ts), the
// "vaal <gem>" search from poe.ninja's rows (search/lookups/vaal-gem.ts).
import { ITEM_BY_REF } from '@/assets/data'
import type { BaseType } from '@/assets/data'

// The imbued support's line, as the trade site words it: "Supported by Level
// 1 Melee Splash". poe.ninja's variant is the support's name without
// " Support" ("Melee Splash"): all 175 Covens variants match a trade line.
const IMBUED_SUPPORT = /^Supported by Level 1 (.+)$/

export function imbuedSupport (refs: readonly string[]): string | null {
  for (const ref of refs) {
    const m = IMBUED_SUPPORT.exec(ref)
    if (m) return m[1]
  }
  return null
}

type GemBase = Pick<BaseType, 'refName' | 'gem'>

// "Vaal Ice Nova (Ice Nova of Frostbolts)" for a transfigured gem whose base
// gem has a Vaal form; null for any other gem.
export function vaalTransfiguredName (gem: GemBase): string | null {
  const normal = gem.gem?.transfigured ? gem.gem.normalVariant : undefined
  if (!normal) return null
  const vaal = ITEM_BY_REF('GEM', `Vaal ${normal}`)?.[0]
  return vaal?.gem?.vaal ? `${vaal.refName} (${gem.refName})` : null
}

// The gem's own poe.ninja name. A Vaal gem's copy names both its forms (the
// name line and a section, Parser.ts parseVaalGem: item.info and
// item.vaalGem, either way round): a Vaal form and a transfigured one make
// poe.ninja's "Vaal <base> (<transfigured>)".
// UNVERIFIED: no real copy of a Vaal transfigured gem has been seen. This
// follows poe.ninja's row names and the way the app reads a Vaal gem's copy.
export function gemNinjaName (info: GemBase, vaalGem?: GemBase): string {
  if (vaalGem) {
    const vaal = [info, vaalGem].find(b => b.gem?.vaal)
    const transfigured = [info, vaalGem].find(b => b.gem?.transfigured)
    if (vaal && transfigured) return `${vaal.refName} (${transfigured.refName})`
  }
  return info.refName
}
