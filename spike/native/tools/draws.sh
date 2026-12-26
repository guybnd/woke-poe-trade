#!/bin/bash
# Draws the price check off screen into out/draws, three at a time. No window shows.
# From spike/native, with woke-app built with --features shots: draws.sh <woke-app>
A=$1; F=../../testing/fixtures; O=out/draws; mkdir -p $O
export WOKE_NATIVE_DATA=${WOKE_NATIVE_DATA:-../../renderer/public} WOKE_NATIVE_ASSETS=${WOKE_NATIVE_ASSETS:-out/assets} WOKE_NATIVE_KEPT=${WOKE_NATIVE_KEPT:-out/kept}
one() { local name=$1 game=$2 item=$3 height=$4; shift 4; "$A" draw "$game" "$F/$item.txt" "$O/$name.png" "$height" "$@" 2>&1 | sed "s/^/$name: /"; [ -s "$O/$name.png" ] || echo "$name: no picture"; }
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
one s1-folded poe1 items/map-rare-t16 1100 search &
one s1-open poe1 items/map-rare-t16 1100 search seller-opens=0 &
one s1-bulk poe1 items/map-rare-t16 1100 search bulk-on &
wait
one s2-open poe2 poe2/RareWaystoneT15Corrupted 1100 search seller-opens=0 &
wait
[ "$(ls $O/*.png | wc -l)" -ge 10 ]
