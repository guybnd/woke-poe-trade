// A short column name for a gem line's wording in the level table, where the
// numbers are "#": "Limit # Fissures" -> "Max fissures", "Deals # to # Cold
// Damage" -> "Cold damage". The full wording shows on the header's hover. A
// "Part: " prefix (Explosion:, Cold Infused:) stays in front: "Explosion cold
// damage". What doesn't match a rule keeps its first few words.

// The unit a cell's number takes from its wording.
export function statUnit (shape: string): '%' | ' m' | ' s' | '' {
  const first = shape.match(/#(%| metres?\b| seconds?\b| second\b)?/)
  const u = first?.[1] ?? ''
  if (u === '%') return '%'
  if (/^ metre/.test(u)) return ' m'
  if (/^ second/.test(u)) return ' s'
  return ''
}

const cap = (s: string) => s.charAt(0).toUpperCase() + s.slice(1)
const low = (s: string) => s.replace(/\b([A-Z])([a-z]+)\b/g, (_, a: string, b: string) => a.toLowerCase() + b)
const tidy = (s: string) => cap(low(s.replace(/\s+/g, ' ').trim()))

// Rules, first match wins. `$1` etc. are the regex groups.
const RULES: Array<[RegExp, (m: RegExpMatchArray) => string]> = [
  [/^(?:Deals )?# to # (?:base |added |additional )?(\w+) (?:damage|thorns damage)\b/i, m => `${m[1]} damage`],
  [/^(?:\w+ )*grants? (?:Allies )?# to # added (?:\w+ )*?(\w+) damage/i, m => `Added ${m[1]}`],
  [/^Adds # to # (\w+) damage/i, m => `Added ${m[1]}`],
  [/^Grants # to # (?:Cold )?(\w+) Thorns/i, () => 'Thorns'],
  [/^# to # Thorns/i, () => 'Thorns'],
  [/^# to # base off hand (\w+) damage/i, m => `Off hand ${m[1]}`],
  [/^(?:Deals )?#( \w+)? damage per second/i, m => `${(m[1] ?? '').trim() || 'Damage'} per sec`],
  [/^(?:\w+ )*?deals # (\w+) damage per second/i, m => `${m[1]} per sec`],
  [/^Deals \+# (\w+) damage per second/i, m => `+${m[1]} per sec`],
  [/^(?:Ignites|Chills enemies) as though dealing # to # (\w+) damage/i, m => `${m[0].startsWith('Ign') ? 'Ignite' : 'Chill'} as ${m[1]}`],
  [/^(?:Debuff )?Inflicts # Decay per second/i, () => 'Decay per sec'],
  [/^Limit # (.+)$/i, m => `Max ${m[1]}`],
  [/^Maximum # (.+)$/i, m => `Max ${m[1]}`],
  [/^\+# to Maximum (.+)$/i, m => `Max ${m[1]}`],
  [/^Can accumulate up to # (.+)$/i, m => `Max ${m[1]}`],
  [/^(.+?) (?:radius is|radius are|are) # metres?/i, m => `${m[1].replace(/ radius$/i, '')} radius`],
  [/^(.+?) is # metres?(?: long)?$/i, m => `${m[1].replace(/ length$/i, '')} length`],
  [/^(.+?) length is # metres?/i, m => `${m[1]} length`],
  [/^(.+?) duration is # seconds?/i, m => `${m[1]} duration`],
  [/^(.+?) lasts for an additional \+# seconds?/i, m => `${m[1]} duration`],
  [/^Curse inflicts #%? to (.+?)(?: Resistances?)?$/i, m => `${m[1].replace(/^Total /, '')}${/Resist/.test(m[0]) ? ' res' : ''}`],
  [/^Curse does not apply to enemies above level #/i, () => 'Max enemy level'],
  [/^Cannot (\w+) (?:enemies|to enemies)? ?(?:of level higher than|above level) #/i, () => 'Max enemy level'],
  [/^Cannot apply (\w+) to enemies of level higher than #/i, () => 'Max enemy level'],
  [/^Curse slows targets by #%/i, () => 'Slow'],
  [/^Curse makes targets deal #% more Damage/i, () => 'Enemy damage'],
  [/^(?:\w+ )*?Fires # (.+?)(?: in a circle)?$/i, m => m[1]],
  [/^Summons # (.+)$/i, m => m[1]],
  [/^Creates # (.+)$/i, m => m[1]],
  [/^Chains \+?# times(.*)$/i, m => `Chains${m[1] ? ' ambushing' : ''}`],
  [/^(?:Bolts )?Pierces? # (?:targets|Targets)/i, () => 'Pierces'],
  [/^Teleports # metres/i, () => 'Distance'],
  [/^(?:\w+ )*?Break # Armour/i, () => 'Armour break'],
  [/^(?:\w+ )*?Breaks? # Armour/i, () => 'Armour break'],
  [/^Grants # Guard$/i, () => 'Guard'],
  [/^Gain (?:an additional )?# Guard (.+)$/i, m => `Guard ${m[1].replace(/^(?:per|when you|for every|if) /i, '')}`],
  [/^Grants # Guard for every # enemy Power/i, () => 'Guard per Power'],
  [/^Regenerates? # (\w+) per second/i, m => `${m[1]} regen`],
  [/^Regenerates # life per enemy/i, () => 'Life per kill'],
  [/^(?:\w+ )+have # maximum Life/i, () => 'Max life'],
  [/^(?:\w+ )+has # maximum Life/i, () => 'Max life'],
  [/^Grants (?:you )?# (.+?) (?:per second|on .+)$/i, m => m[1]],
  [/^Grants # (.+)$/i, m => m[1]],
  [/^(?:Gain|Grants?) a (.+?) every # seconds/i, m => `${m[1]} every`],
  [/^Gains a Stage every # seconds?, up to a maximum of # Stages/i, () => 'Stage every / max'],
  [/^Gains a stage every # seconds?/i, () => 'Stage every'],
  [/^(?:\w+ )*?every # seconds?$/i, () => 'Every'],
  [/^# seconds between (.+)$/i, m => `${m[1]} every`],
  [/^Sacrifices up to # (.+)$/i, m => m[1]],
  [/^Transforms up to # (.+)$/i, m => m[1]],
  [/^Stores #% of (.+?), up to #$/i, m => `Stores ${m[1].replace(/ damage.*$/i, '')}`],
  [/^Requires # Glory/i, () => 'Glory'],
  [/^Inflicts # (.+)$/i, m => m[1]],
  [/^Empowered (?:Attacks?|Spells|Skill) (?:Gain|gains) #% of (?:damage|Damage) as (?:extra )?(\w+)/i, m => `Gain as ${m[1]}`],
  [/^Buff grants #% of damage Gained as (\w+)/i, m => `Gain as ${m[1]}`],
  [/^(?:.+? )?#% more (.+?)(?: with .+| inflicted| while .+| to .+| per .+| from .+)?$/i, m => `More ${m[1]}`],
  [/^(?:.+? )?#% increased (.+?)(?: while .+| during .+| you inflict| from .+| on .+| per .+)?$/i, m => `Inc. ${m[1]}`],
  [/^(?:.+? )?#% (?:Surpassing )?chance to (.+)$/i, m => `Chance to ${m[1]}`]
]

// Lines no rule names well, by their wording (after any "Part: " prefix).
const OWN: Record<string, string> = {
  "#% of recovery from your Flasks is also granted to Allies in your Presence": "Flask share",
  "Totem has +#% to all Elemental Resistances": "Totem ele res",
  "Totem has +#% to Chaos Resistance": "Totem chaos res",
  "This Skill's base cost is equal to #% of the base costs of Socketed Skills": "Cost share",
  "Non-Channelling Spells cost an additional #% of your maximum Mana": "Extra spell cost",
  "Empowered Attacks deal # to # additional Cold damage": "Empowered cold",
  "You have Culling Strike against Rare and Unique enemies that have been in your Presence for a total of at least # seconds": "Cull after",
  "Fire-Infused explosion deals # to # Fire damage": "Explosion damage",
  "Ignites as though dealing # to # Fire damage": "Ignite as fire",
  "When Hit by an enemy, gain Armour equal to #% of Energy Shield lost": "Armour from ES lost",
  "#% of Empowered Skill's attack time is added to this skill's cooldown, to a maximum of # seconds": "Cooldown share",
  "#% of Empowered Skill's cast time is added to this Skill's cooldown": "Cooldown share",
  "Non-weapon blades disintegrate after # Hits": "Blade hits",
  "Minions take #% increased damage from Hits while shielded": "Minion damage taken",
  "Stores #% of Physical Attack damage dealt, up to #": "Stored damage",
  "Stores #% of mitigated Physical damage, up to #": "Stored damage",
  "Stores #% of damage per second of Poisons, up to #": "Stored damage",
  "Gain # Guard per Darkness consumed": "Guard per darkness",
  "Gain a Frenzy Charge when you Freeze, Electrocute or Pin an enemy, no more than once every # seconds": "Frenzy charge every",
  "Dashes and Strikes # additional Cullable targets": "Extra targets",
  "When you enter Ready Stance with Supported Skills, gain Guard equal to #% of maximum Life plus #": "Guard from life",
  "Deals Physical damage equal to #% of Corpse's maximum Life": "Corpse life damage",
  "After the first # seconds, drains # Darkness per second, increasing by #% each second": "Darkness drain",
  "Consumes Parried on Hit to grant # Frenzy Charges": "Frenzy charges",
  "Spends up to # Runic Ward to Revive Minions with total maximum Life equal to # times the Runic Ward spent": "Runic ward spent",
  "Projectiles which pass through the wall deal # to # Added Fire Damage": "Added fire",
  "Projectiles which pass through the Infused wall deal # to # Added Lightning Damage": "Added lightning",
  "Cultivates # Mushrooms per Skill Use": "Mushrooms per use",
  "Calls down a Bloodmoon Beam on a target and up to # other targets, all within # metres of you": "Extra targets",
  "Calls down a Moonbeam on a target and up to # other targets, all within # metres of you": "Extra targets",
  "You can store up to # collected Minion Life": "Max minion life",
  "Ignites as though dealing #% of Overkill damage as unscalable Fire damage": "Ignite",
  "Each Poison affecting enemies you Kill is Spread to an enemy within # metres": "Spread range",
  "#% chance to Hinder enemies on spreading Poison to them": "Hinder chance",
  "Lightning Bolts strike the targets of your next # Attack Hits after killing a Shocked enemy with Attack damage": "Bolt hits",
  "Guard equal to #% of Runic Ward spent": "Guard from ward",
  "Gains # milliseconds of fuel per Mana spent": "Fuel per mana",
  "Lose # Runic Ward per second while on a Leyline": "Ward lost per sec",
  "Fires beams at up to # additional Enemies near the target": "Extra targets",
  "# additional bolts if a Shocked enemy is in the target area": "Extra bolts",
  "#% chance to create an additional Remnant": "Extra remnant chance",
  "Each Remnant grants # Mana": "Mana per remnant",
  "Each Remnant grants # Runic Ward": "Ward per remnant",
  "Empowered Spells Split to # additional targets": "Split targets",
  "Overgrown Pustules gain bonuses as though target is taking # additional Poison damage per second": "Pustule poison",
  "Overgrown Pustules count as taking # additional Poison damage per second": "Pustule poison",
  "Generates # Verisium Infusions": "Infusions",
  "+# metres to Melee Strike Range": "Strike range",
  "Consumes the target's Blood Loss to cause it to Lose Life equal to #% of consumed Blood Loss at a rate of #% of maximum Life per second": "Blood loss consumed",
  "You take #% of damage from Blocked Hits": "Blocked damage taken",
  "Minions Revive #% more slowly": "Slower revive",
  "#% Surpassing Chance to spawn a Scrap Part Remnant when one of your Grenades or Traps Detonates": "Scrap remnant chance",
  "Minimum duration between consumptions is # seconds": "Consume cooldown",
  "Remnants can be collected from #% further away": "Pickup range",
  "Can target Minions with # Life or less": "Minion life cap",
  "If any target Hit by Bolt is Shocked, also Shocks all Enemies within a # metre radius": "Shock radius",
  "Blessing recovers # Life and removes Curses and Elemental Ailments": "Blessing life",
  "Tornado disappears after being Hit # times": "Hits to break",
  "On dealing Elemental Damage with a Hit, gain # Affinity of the highest Elemental Damage type and lose # Affinity of the other types": "Affinity gain",
  "Gain # Guard when you Stun an Enemy": "Guard on stun",
  "Gain an additional # Guard if Heavy Stunning": "Guard on heavy stun",
  "Poisoning the plant causes it to deal additional Chaos Damage per second equal to #% of Poison Damage per second": "Poison share",
  "Ambushing an enemy Empowers your next # Melee Attacks to Trigger Virulent Burst on Hit": "Empowered attacks",
  "Summon one Wardbound Minion on Skill use and an additional Minion for each additional # Runic Ward spent": "Ward per minion",
  "Links enemies' fates for # second duration": "Link duration",
  "Removes # Decay from targets per second": "Decay removed",
  "Bolts Chain to # enemies": "Chains",
  "A Raven joins the Flock every # seconds while a Rare or Unique enemy is in your Presence": "Raven every",
  "Withers enemies in your Presence every # seconds": "Wither every",
  "Spears emerge within a # metre length cone": "Cone length",
  "Deals +# Chaos damage per second if target has Decay": "Chaos vs decay",
  "Sacrifices up to # Life": "Life sacrificed",
  "Pustules Detonate #% faster per # damage target has taken from Poison": "Detonate faster",
  "Pustules Detonate #% faster per # damage taken from Poison": "Detonate faster",
  "Pustules have maximum bonus to damage and radius once target has taken # total damage from Poison": "Poison to max",
  "Pustules have maximum bonus to damage and radius after taking # total damage from Poison": "Poison to max",
  "Hits immediately activate Wind Blades on targets, as though they stored #% more damage": "Stored damage",
  "Grants you # Flask charges per second": "Flask charges per sec",
  "Curse inflicts # to Total Armour": "Enemy armour",
  "#% more Armour, Evasion and Energy Shield while you have an Endurance Charge": "More defences",
  "#% increased Trap Cooldown Recovery Rate during Buff effect": "Trap cooldown"
}

const FILLER = /^(?:a|an|the|of|to|and|is|are|your|you|this|skill's|with|for|on|in|by|up|has|have|that|which|when|while|deals?|grants?|gain|gains|#|#%|\+#|\+#%)$/i

export function statName (shape: string): string {
  // One column can hold several lines with the same numbers ("Fireball:
  // bolt · Explosion · Firebolts"): named after the first.
  const first = shape.split(' · ')[0]
  const pre = /^([A-Z][\w' -]{0,24}): (.+)$/.exec(first)
  const prefix = pre?.[1] ?? ''
  const rest = pre?.[2] ?? first
  let name = OWN[rest] ?? ''
  if (!name) for (const [re, f] of RULES) {
    const m = rest.match(re)
    if (m) { name = f(m); break }
  }
  if (!name) {
    const words = rest.split(/\s+/).filter(w => !FILLER.test(w.replace(/[,.]$/, '')))
    name = words.slice(0, 3).join(' ').replace(/[,.]$/, '')
  }
  name = name.replace(/\bmaximum\b/i, 'max').replace(/\bmetres?\b/i, '').replace(/\bseconds?\b/i, '')
  // The prefix names the part: "Explosion", "Cold Infused".
  // A word the prefix already says isn't said twice: "Lightning Bolts" +
  // "Lightning damage" is "Lightning bolts damage".
  const said = new Set(prefix.toLowerCase().split(/[\s-]+/))
  const own = prefix ? name.split(' ').filter(w => !said.has(w.toLowerCase())).join(' ') || name : name
  const full = prefix ? `${prefix} ${low(own)}` : name
  return tidy(full)
}
