// PoE 2's build tags for the Megalomaniac searcher: the same groups and the
// same idea as PoE 1's (../tags.ts), read against PoE 2's notable wording
// ("Critical Hit", "Presence", "Deflection"). PoE 2 has no build import yet,
// so no tag carries gem names: you pick the tags yourself. Weapons still to
// ship (axes, swords, flails...) have notables on the tree that trade can't
// search yet, so they have no tag.
// No app imports here: the tests load it on its own.
import type { TagDef, TagGroup } from '../tags'

const t = (id: string, group: TagGroup, notable: RegExp, damage?: boolean, self?: boolean): TagDef => ({ id, group, notable, damage, self })

export const POE2_TAGS: readonly TagDef[] = [
  // Damage type
  t('Physical', 'Damage type', /physical|bleed|impale|armour break|\bpin\b/, true),
  t('Fire', 'Damage type', /(?<!to |skills )\bfire\b(?! (an? |\d+ )?(additional|projectile|arrow|bolt))|burning|ignite/, true),
  t('Cold', 'Damage type', /\bcold\b|freez|chill|frozen/, true),
  t('Lightning', 'Damage type', /lightning|shock|electrocut/, true),
  t('Chaos', 'Damage type', /\bchaos\b|poison|wither/, true),
  t('Elemental', 'Damage type', /elemental/, true),
  t('Extra damage', 'Damage type', /converted|as extra/),
  t('Penetration', 'Damage type', /penetrat|-\d+% to .*resistance/),
  t('Exposure', 'Damage type', /exposure/),
  // Skill kind
  t('Attacks', 'Skill kind', /\battacks?\b|with hits/, true),
  t('Spells', 'Skill kind', /\bspells?\b|cast speed/, true),
  t('Melee', 'Skill kind', /melee/),
  t('Projectiles', 'Skill kind', /projectile|arrow|bolt/, true),
  t('Area', 'Skill kind', /area of effect|\barea\b/),
  t('Channelling', 'Skill kind', /channel/),
  t('Slams', 'Skill kind', /\bslams?\b|aftershock/),
  t('Strikes', 'Skill kind', /(?<!critical |culling )\bstrikes?\b/),
  t('Empowered attacks', 'Skill kind', /empowered/),
  t('Grenades', 'Skill kind', /grenade/),
  t('Totems', 'Skill kind', /totem/),
  t('Triggered spells', 'Skill kind', /\btrigger(s|ing)?\b|invocation|\benergy\b(?! shield)/),
  t('Warcries', 'Skill kind', /warcr/),
  t('Combo', 'Skill kind', /\bcombo\b/),
  t('Remnants', 'Skill kind', /remnant/),
  t('Cooldowns', 'Skill kind', /cooldown/),
  t('Skill duration', 'Skill kind', /skill effect duration|skill duration/),
  t('Shapeshift', 'Skill kind', /shapeshift|\bbear\b|\bwolf\b|wyvern/),
  // Minions
  t('Minions', 'Minions', /minion|companion|\bbeast\b|offering|skeleton|zombie/),
  t('Companions', 'Minions', /companion/),
  t('Offerings', 'Minions', /offering/),
  t('Command skills', 'Minions', /command skill/),
  t('Corpses', 'Minions', /corpse/),
  t('Minion life', 'Minions', /(minions?|companions?) .*(maximum life|regenerate|recover|resistances|armour|evasion)/),
  t('Minion damage', 'Minions', /(minions?|companions?) .*(damage|critical|attack speed|cast speed)/),
  // Weapon
  t('Bows', 'Weapon', /\bbows?\b|arrow|quiver/),
  t('Crossbows', 'Weapon', /crossbow|\bbolts?\b/),
  t('Wands & staves', 'Weapon', /\bwands?\b|\bstaff|staves/),
  t('Quarterstaves', 'Weapon', /quarterstaff|quarterstaves/),
  t('Spears', 'Weapon', /\bspears?\b/),
  t('Maces', 'Weapon', /\bmaces?\b/),
  t('Two-handed', 'Weapon', /two handed/),
  t('One-handed', 'Weapon', /one handed/),
  t('Dual wield', 'Weapon', /dual wield/),
  t('Shield', 'Weapon', /(?<!energy )\bshields?\b|buckler|\bparry/),
  t('Focus', 'Weapon', /\bfocus\b/),
  // Ailments & DoT
  t('Bleed', 'Ailments & DoT', /bleed/, true),
  t('Poison', 'Ailments & DoT', /poison/, true),
  t('Ignite', 'Ailments & DoT', /ignite/, true),
  t('Freeze', 'Ailments & DoT', /freez|frozen/),
  t('Chill', 'Ailments & DoT', /chill/),
  t('Shock', 'Ailments & DoT', /shock/),
  t('Electrocute', 'Ailments & DoT', /electrocut/),
  t('Ailments', 'Ailments & DoT', /\bailments?\b/),
  t('Ailment avoidance', 'Ailments & DoT', /avoid .*(ignite|freez|chill|shock|bleed|poison|ailment)|cannot be (ignited|frozen|chilled|shocked|poisoned)|immune to|ailment threshold/),
  // Crit & speed
  t('Crit', 'Crit & speed', /critical/, true),
  t('Accuracy', 'Crit & speed', /accuracy/),
  t('Attack speed', 'Crit & speed', /attack speed/),
  t('Cast speed', 'Crit & speed', /cast speed/),
  t('Projectile speed', 'Crit & speed', /projectile speed/),
  t('Area of effect', 'Crit & speed', /area of effect/),
  // Buffs & debuffs
  t('Spirit & reservation', 'Buffs & debuffs', /\bspirit\b|reservation|persistent buff/),
  t('Presence', 'Buffs & debuffs', /\bpresence\b/),
  t('Heralds', 'Buffs & debuffs', /herald/),
  t('Curses', 'Buffs & debuffs', /\bcurses?\b|\bhex/),
  t('Marks', 'Buffs & debuffs', /\bmarks?\b/),
  t('Banners', 'Buffs & debuffs', /banner|glory/),
  t('Onslaught', 'Buffs & debuffs', /onslaught/),
  t('Rage', 'Buffs & debuffs', /\brage\b/),
  t('Stun & daze', 'Buffs & debuffs', /(?<!avoid |against )\bstun|\bdaze|heavy stun|knock/),
  t('Armour break', 'Buffs & debuffs', /armour break|fully broken/),
  t('Blind', 'Buffs & debuffs', /blind/),
  t('Hinder & slow', 'Buffs & debuffs', /hinder|maim|\bslow(s|ed|ing)?\b(?! (start|potency of debuffs on you))/),
  t('Pin & immobilise', 'Buffs & debuffs', /\bpin\b|pinned|immobili/),
  t('Infusions', 'Buffs & debuffs', /infusion/),
  t('Volatility', 'Buffs & debuffs', /volatility/),
  // Charges
  t('Endurance charges', 'Charges', /endurance charge/),
  t('Frenzy charges', 'Charges', /frenzy charge/),
  t('Power charges', 'Charges', /power charge/),
  // Defence
  t('Life', 'Defence', /\blife\b/, false, true),
  t('Energy shield', 'Defence', /energy shield/),
  t('Low life', 'Defence', /low life/),
  t('Armour', 'Defence', /armour(?! break)/),
  t('Evasion', 'Defence', /evasion/),
  t('Deflection', 'Defence', /deflect/),
  t('Block', 'Defence', /\bblock/),
  t('Max resistances', 'Defence', /maximum .*resistance/),
  t('Resistances', 'Defence', /resistances?\b/),
  t('Stun threshold', 'Defence', /stun threshold|stun buildup|stun recovery/),
  t('Thorns', 'Defence', /thorns/),
  t('Damage taken as', 'Defence', /damage taken as|taken from mana before life|damage taken recoup/),
  // Recovery
  t('Leech', 'Recovery', /leech/),
  t('Regeneration', 'Recovery', /regenerat/),
  t('Recoup', 'Recovery', /recoup/),
  t('On kill', 'Recovery', /on kill|killed recently|when you kill|you kill/),
  t('Mana', 'Recovery', /\bmana\b/),
  t('Cost efficiency', 'Recovery', /cost efficiency|mana cost|life cost/),
  // Flasks & other
  t('Flasks', 'Flasks & other', /flask/),
  t('Charms', 'Flasks & other', /\bcharms?\b/),
  t('Movement speed', 'Flasks & other', /movement speed/),
  t('Strength', 'Flasks & other', /strength/),
  t('Dexterity', 'Flasks & other', /dexterity/),
  t('Intelligence', 'Flasks & other', /intelligence/),
  t('Attributes', 'Flasks & other', /attributes|per \d+ (strength|dexterity|intelligence)/),
  t('Support gems', 'Flasks & other', /support gem|socketed/)
]

// PoE 2's minion line knows companions and beasts too.
export const POE2_MINION_LINE = /minion|companion|\bbeasts?\b|zombie|skeleton|spectre/

// A line about your defences, in PoE 2's words too ("Magnitude of Ignite on
// you", "Immune to Poison", "Critical Hits against you", "Armour Break
// taken"): it doesn't make a notable a fit for a kind of damage or skill.
// Lines about enemies, penetration or exposure are never yours to defend.
export const POE2_DEFENCE_LINE = /^(?!.*(penetrat|exposure|enem)).*?(?:^\+?\d+% to [a-z ]*resistances?$|maximum [a-z ]*resistance|\bavoid|cannot be|unaffected|damage reduction|\bremove|damage taken|\btaken\b|\bblock\b|\bon you\b|against you|\bimmune to|\bwhile you are\b.*(ignited|frozen|chilled|shocked|poisoned|bleeding)|\bresistances?\b.*(fire|cold|lightning|chaos)|(fire|cold|lightning|chaos) resistance)/

export const POE2_TAG_BY_ID: ReadonlyMap<string, TagDef> = new Map(POE2_TAGS.map(x => [x.id, x]))
