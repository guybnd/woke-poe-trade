// PoE 1's ascendancies, each with its class. No app imports.
export type ClassName = 'Duelist' | 'Marauder' | 'Ranger' | 'Scion' | 'Shadow' | 'Templar' | 'Witch'

export const ASCENDANCY_CLASS: Record<string, ClassName> = {
  Slayer: 'Duelist',
  Gladiator: 'Duelist',
  Champion: 'Duelist',
  Juggernaut: 'Marauder',
  Berserker: 'Marauder',
  Chieftain: 'Marauder',
  Deadeye: 'Ranger',
  // The tree still calls the Warden "Raider" (it replaced Raider in 3.25).
  Raider: 'Ranger',
  Pathfinder: 'Ranger',
  Warden: 'Ranger',
  Ascendant: 'Scion',
  Reliquarian: 'Scion',
  Assassin: 'Shadow',
  Saboteur: 'Shadow',
  Trickster: 'Shadow',
  Inquisitor: 'Templar',
  Hierophant: 'Templar',
  Guardian: 'Templar',
  Necromancer: 'Witch',
  Occultist: 'Witch',
  Elementalist: 'Witch'
}
