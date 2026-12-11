// A league's name for a tight spot (the price check's title bar): "Conquerors
// of Wraeclast" is "Conquerors", "HC Conquerors of Wraeclast" "HC Conquerors",
// PoE 1's "Settlers of Kalguur" "Settlers". A name whose "of" part starts with
// "the" ("Rise of the Abyssal", "Dawn of the Hunt") would be left with half a
// name, so it stays whole, as does a private league ("... (PL12345)").
export function shortLeagueName (id: string): string {
  if (id.includes('(')) return id
  const m = /^(.+?) of (?!the )[A-Z][\w']*$/.exec(id)
  return m ? m[1] : id
}
