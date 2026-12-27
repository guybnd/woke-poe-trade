# Runs on the devbox, sent there by dev.mjs: the whole app for Windows, from the newest native-release-prep with this
# feature in it, and the others that are being tried and aren't merged yet.
#   bash -s <its work folder> <the feature's name> <commit> <title, base64> <alone or -> <the laptop has these files>
# What it says goes to stderr; the new version, packed, is all there is on stdout.
set -uo pipefail
work=$1 name=$2 commit=$3 title=$(base64 -d <<< "$4") alone=$5 has=$6
repo=$work/woke-poe-trade d=$work/native-dev list=$work/native-dev.list
exec 3>&1 1>&2
exec 9> $d.lock; flock -n 9 || { echo "Another feature is being loaded: this one is next."; flock 9; }
from=$(date +%s)
git -C $repo fetch -q origin native-release-prep || exit 1
base=$(git -C $repo rev-parse origin/native-release-prep)
[ -d $d ] || git -C $repo worktree add -q --detach $d $base || exit 1
cd $d || exit 1; touch $list
stage=$(mktemp -d /var/tmp/woke-dev.XXXXXX) || exit 1
trap 'rm -rf "${stage:?}"' EXIT; trap 'exit 143' TERM

join () { git merge -q --no-ff -m "Dev copy: $1" $2 > /dev/null 2>&1 || { git merge --abort 2> /dev/null; git reset -q --hard; return 1; }; }
begin () {
  git checkout -q --detach -f $base && git clean -fdq || exit 1
  join "$name" $commit || { echo "It clashes with the newest native-release-prep: merge that into your branch first."; exit 1; }
}
begin; with=()
[ "$alone" = alone ] && : > $list
while IFS=$'\t' read -r n c t; do
  [ -n "$n" ] && [ "$n" != "$name" ] || continue
  was=$(git rev-parse HEAD^{tree})
  if ! join "$n" $c; then echo "Left out, it clashes with this one: $t"; continue; fi
  # Merged meanwhile: it is in native-release-prep already.
  [ "$was" = "$(git rev-parse HEAD^{tree})" ] || with+=("$n"$'\t'"$c"$'\t'"$t")
done < $list

. $work/rust/env.sh
export GPUI_SHADERS_DIR=$work/native-installer-tmp/fxc/out CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=x86_64-w64-mingw32-clang CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=12 CARGO_PROFILE_FAST_STRIP=true WOKE_HEAVY=short
export PATH=$(ls -d $work/native-builds-tmp/mingw/*/bin | head -1):$PATH
exe=$d/spike/native/target/x86_64-pc-windows-gnullvm/fast/woke-app.exe
app () { (cd spike/native && $work/heavy --gb 5 cargo build --profile fast -p woke-app --bin woke-app --target x86_64-pc-windows-gnullvm) > $stage/said 2>&1; }

# The old app's pages, the art and the data: only what the laptop hasn't got.
files () { git ls-tree HEAD renderer/ spike/native/tools/assets/ | grep -vP '\t(renderer/(test|scripts)|.*\.test\.mjs)$' | sha256sum | cut -c1-12; }
pages () {
  local to=$stage/files-$1 p=renderer/public
  mkdir -p $to/public/images $to/public/spare-tree
  [ -e renderer/node_modules ] || ln -s $(realpath $work/native-release-prep/renderer/node_modules) renderer/node_modules
  (cd renderer && $work/heavy --gb 3 npx vite build --outDir $to/page --emptyOutDir) > $stage/page 2>&1 && node spike/native/tools/assets/pack.mjs --if-changed >> $stage/page 2>&1 || { tail -20 $stage/page; return 1; }
  cp -r spike/native/out/assets $to/assets
  cp -rL $p/data $p/sounds $to/public/ && cp -rL $p/images/{app-icons,poe2-art,poe2-tree} $to/public/images/ && cp -rL $p/spare-tree/{assets,data.json} $to/public/spare-tree/ || return 1
  (cd renderer && find src/web/woke/loot-filter -name '*.json' -exec cp -L --parents {} $to/ \;)
}
key=$(files); page=
need () { case ",$has," in *",$key,"*) ;; *) pages $key & page=$! ;; esac; }
need
if ! app && [ ${#with[@]} -gt 0 ]; then
  echo "It doesn't compile together with the others being tried, so it goes in alone."
  [ -z "$page" ] || wait $page
  begin; with=(); was=$key key=$(files)
  [ $key = $was ] || { page=; need; }
  app
fi
grep -q '^ *Finished' $stage/said || { grep -A12 '^error' $stage/said | head -60; echo "It doesn't compile."; exit 1; }
[ -z "$page" ] || wait $page || { echo "The pages didn't build."; exit 1; }

{ printf '%s\t%s\t%s\n' "$name" $commit "$title"; [ ${#with[@]} = 0 ] || printf '%s\n' "${with[@]}"; } > $list
# Or git would throw away what is still to go into the next one.
while IFS=$'\t' read -r n c t; do git update-ref refs/dev/$n $c; done < $list
id=$(date +%Y%m%d-%H%M%S)
mkdir $stage/out $stage/out/$id && cp $exe $stage/out/$id/ || exit 1
[ -z "$page" ] || mv $stage/files-$key $stage/out/
node -e 'const [to,id,title,files,commit,list]=process.argv.slice(1);const fs=require("fs");fs.writeFileSync(to,JSON.stringify({id,title,files:"files-"+files,commit,has:fs.readFileSync(list,"utf8").trim().split("\n").map(l=>l.split("\t")[2])}))' $stage/out/new.json $id "$title" $key $commit $list || exit 1
echo "Built in $(( $(date +%s) - from )) s."
# English only, as in a release.
tar -C $stage/out --owner=0 --group=0 --numeric-owner --exclude='*/data/ru' --exclude='*/data/ko' --exclude='*/data/cmn-Hant' --exclude='*/data/poe2/ru' --exclude='*/data/poe2/ko' --exclude='*/data/poe2/cmn-Hant' -cf - . | gzip -1 >&3
