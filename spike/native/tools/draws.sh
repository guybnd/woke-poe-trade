#!/bin/bash
# Draws the price check off screen into out/draws, three at a time. No window shows.
# From spike/native, with woke-app built with --features shots: draws.sh <woke-app>
A=$1; F=../../testing/fixtures; O=out/draws; mkdir -p $O
export WOKE_NATIVE_DATA=${WOKE_NATIVE_DATA:-../../renderer/public} WOKE_NATIVE_ASSETS=${WOKE_NATIVE_ASSETS:-out/assets} WOKE_NATIVE_KEPT=${WOKE_NATIVE_KEPT:-out/kept}
one() { local name=$1 game=$2 item=$3 height=$4; shift 4; case $item in name:*) ;; *) item="$F/$item.txt" ;; esac; "$A" draw "$game" "$item" "$O/$name.png" "$height" "$@" 2>&1 | sed "s/^/$name: /"; [ -s "$O/$name.png" ] || echo "$name: no picture"; }
R=items/rare-body-armour-tiers; X=poe2/HighDamageRareItem
one p1-details poe1 $R 1000 details &
one p1-menu poe1 $R 1000 menu=Life &
one p1-tiers poe1 $R 1000 split=Life menu=Life tiers &
wait
one p2-menu poe2 $X 1000 menu=Damage &
one p1-add-list poe1 $R 1200 "type=maximum life" &
one p2-add-rune poe2 $X 1200 "type=iron rune" &
wait
one p2-add-unusual poe2 $X 1200 "type=movement speed" &
one p1-groups poe1 $R 1200 "add=maximum life" "group=Count" "add=fire res" "add=cold res" &
one p2-weighted poe2 $X 1200 "add=attack speed" "group=Not" "add=reflect" "group=Weighted sum" "add=increased damage" &
wait
one p1-group-menu poe1 $R 1000 group=open &
one p2-grip poe2 pickers/poe2/grip-of-kulemak 1000 &
one p2-grip-list poe2 pickers/poe2/grip-of-kulemak 1000 "pick-type=" &
one p2-grip-off poe2 pickers/poe2/grip-of-kulemak 1000 "pick-tick=Mana" &
wait
# The search box of maps and waystones: blank, filled, its list, a button's menu, a copied one.
M=name:Map; W="name:Waystone (Tier 15)"
one p1-map-blank poe1 "$M" 800 &
one p2-map-blank poe2 "$W" 800 &
one p1-map-filled poe1 "$M" 1000 map=goal=Maps "map=has=Hexproof" "map=not=Chilled Ground" "map=not=Burning Ground" map=save=Mine &
wait
one p2-map-filled poe2 "$W" 1000 map=goal=Rarity "map=has=Monster Damage Penetrates" "map=not=Chilled Ground" "map=not=Ignited Ground" map=save=Mine &
one p1-map-list poe1 "$M" 1000 "map=not=Chilled Ground" map=list= &
one p2-map-list poe2 "$W" 1000 "map=not=Chilled Ground" map=list= &
wait
one p1-map-menu poe1 "$M" 800 map=save=Mine map=farm-menu=Mine &
one p2-map-menu poe2 "$W" 800 map=replace=Rarity map=farm-menu=Rarity &
one p1-map-copied poe1 items/map-rare-t16-deadly 1200 map=goal=Currency &
wait
one p2-map-copied poe2 poe2/RareWaystoneT15Corrupted 1200 map=goal=Rarity &
one p1-map-many poe1 "$M" 800 map=many map=kinds &
wait
[ "$(ls $O/*.png | wc -l)" -ge 21 ]
