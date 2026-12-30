#!/usr/bin/env bash
# The price archive (price-hours.sh) and its copy in Guy's private Cloudflare bucket, so the devbox isn't its only home.
#   price-archive-copy.sh copy <archive> <key file> <list>   sends what isn't there yet
#   price-archive-copy.sh back <archive> <key file> <list>   brings back what is missing here
# <list>: the files known to be there. The key file has the access key, its secret and the address
# (https://<account>.r2.cloudflarestorage.com), a line each, in any order. Neither deletes or replaces a file, here or there.
set -euo pipefail
[ $# = 4 ] || { sed -n 2,6p "$0"; exit 2; }
way=$1 archive=$2 key=$3 list=$4 bucket=woke-price-archive
# The account in the address is 32 of the same signs: the access key is the one on a line without an address.
id=$(grep -viE 'cloudflarestorage' "$key" | grep -oiE '\b[0-9a-f]{32}\b' | head -1 || true)
secret=$(grep -oiE '\b[0-9a-f]{64}\b' "$key" | head -1 || true)
host=$(grep -oiE '[0-9a-f]{32}(\.eu|\.fedramp)?\.r2\.cloudflarestorage\.com' "$key" | head -1 || true)
[ -n "$id" ] && [ -n "$secret" ] && [ -n "$host" ] || { echo "$way: the key file needs an access key, its secret and the address"; exit 1; }
# The key goes in by standard input: a command line can be read by others. So do more of curl's options, if any.
ask() { { printf 'user = "%s:%s"\n' "$id" "$secret"; [ -z "${more:-}" ] || cat "$more"; } | curl -K - -sS --fail --retry 2 --aws-sigv4 aws:amz:auto:s3 "$@"; }
touch "$list"; n=0
case $way in
copy)
  all=$(cd "$archive" && find . -name '*.gz' -not -path './.back/*' -printf '%P\n' | sort)
  # 1: nothing is left to send. Anything else went wrong, and must not pass for that.
  new=$(grep -vxFf "$list" <<< "$all") || [ $? = 1 ] || { echo "copy: $list can't be read"; exit 1; }
  while IFS= read -r f; do
    [ -n "$f" ] || continue
    sum=$(md5sum "$archive/$f" | cut -d' ' -f1)
    to=$(python3 -c 'import sys, urllib.parse as u; print(u.quote(sys.argv[1]))' "$f")
    said=$(ask --max-time 60 -T "$archive/$f" -D - -o /dev/null "https://$host/$bucket/$to") || { echo "copy: $f was refused; $n copied"; exit 1; }
    grep -qi "^etag: \"$sum\"" <<< "$said" || { echo "copy: $f arrived damaged; $n copied"; exit 1; }
    echo "$f" >> "$list"; n=$((n + 1))
  done <<< "$new"
  echo "copied $n to Cloudflare, $(wc -l < "$list") are there";;
back)
  tmp=$archive/.back; rm -rf "$tmp"; mkdir -p "$tmp/new"; trap 'rm -rf "$tmp"' EXIT
  # What is there, a thousand at a time: sum and name.
  next=
  while :; do
    ask --max-time 60 -o "$tmp/page" "https://$host/$bucket?${next:+continuation-token=$next&}list-type=2&max-keys=1000" || { echo "back: Cloudflare gave no list"; exit 1; }
    next=$(python3 - "$tmp/page" "$tmp/there" <<'P'
import sys, urllib.parse, xml.etree.ElementTree as X
page = X.parse(sys.argv[1]).getroot(); ns = page.tag[:page.tag.index('}') + 1]
with open(sys.argv[2], 'a') as out:
    for c in page.iter(ns + 'Contents'): print(c.findtext(ns + 'ETag').strip('"'), c.findtext(ns + 'Key'), sep='\t', file=out)
print(urllib.parse.quote(page.findtext(ns + 'NextContinuationToken') or '', safe=''))
P
)
    [ -n "$next" ] || break
  done
  # Those that aren't here, several at once.
  more=$tmp/ask; python3 - "$archive" "$tmp" "https://$host/$bucket/" > "$more" <<'P'
import os, sys, urllib.parse
archive, tmp, at = sys.argv[1:]
for line in open(tmp + '/there'):
    name = line.rstrip('\n').split('\t')[1]
    if name.startswith('/') or '..' in name.split('/') or '"' in name or '\\' in name: sys.exit(f'back: odd name {name!r}')
    if not os.path.exists(f'{archive}/{name}'): print(f'url = "{at}{urllib.parse.quote(name)}"\noutput = "{tmp}/new/{name}"')
P
  [ ! -s "$more" ] || ask -Z --parallel-max 8 --create-dirs --max-time 3000 || echo "back: some didn't come"
  bad=0 kept=0
  while IFS=$'\t' read -r sum f; do
    if [ -e "$archive/$f" ]; then
      if [ "$(md5sum "$archive/$f" | cut -d' ' -f1)" = "$sum" ]; then echo "$f" >> "$tmp/same"; kept=$((kept + 1)); else echo "back: $f is another here than there, both left alone"; bad=$((bad + 1)); fi
    elif [ -e "$tmp/new/$f" ] && [ "$(md5sum "$tmp/new/$f" | cut -d' ' -f1)" = "$sum" ]; then
      mkdir -p "$(dirname "$archive/$f")"; mv "$tmp/new/$f" "$archive/$f"; echo "$f" >> "$tmp/same"; n=$((n + 1))
    else echo "back: $f is missing or damaged"; bad=$((bad + 1)); fi
  done < <(cat "$tmp/there" 2> /dev/null || true)
  # From now on the list says what really is there.
  sort -u "$tmp/same" > "$list.new" 2> /dev/null || : > "$list.new"; mv "$list.new" "$list"
  echo "$n back from Cloudflare, $kept were here"
  [ $bad = 0 ];;
*) sed -n 2,6p "$0"; exit 2;;
esac
