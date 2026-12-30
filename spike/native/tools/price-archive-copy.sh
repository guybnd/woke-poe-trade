#!/usr/bin/env bash
# Copies the price archive (price-hours.sh) to Guy's private Cloudflare bucket, so the devbox isn't its only home.
#   price-archive-copy.sh <archive> <key file> <list of what is copied>
# The key file has the access key, its secret and the bucket's address (https://<account>.r2.cloudflarestorage.com[/<bucket>]),
# a line each, in any order. It only adds files, and never deletes or replaces one here or there.
set -euo pipefail
archive=$1 list=$3 bucket=woke-price-archive
key=$2
# The account in the address is 32 of the same signs: the access key is the one on a line without an address.
id=$(grep -viE 'cloudflarestorage' "$key" | grep -oiE '\b[0-9a-f]{32}\b' | head -1 || true)
secret=$(grep -oiE '\b[0-9a-f]{64}\b' "$key" | head -1 || true)
host=$(grep -oiE '[0-9a-f]{32}(\.eu|\.fedramp)?\.r2\.cloudflarestorage\.com' "$key" | head -1 || true)
[ -n "$id" ] && [ -n "$secret" ] && [ -n "$host" ] || { echo "copy: the key file needs an access key, its secret and the address"; exit 1; }
touch "$list"; n=0
while IFS= read -r f; do
  sum=$(md5sum "$archive/$f" | cut -d' ' -f1)
  # The key goes in by standard input: a command line can be read by others.
  said=$(printf 'user = "%s:%s"\n' "$id" "$secret" | curl -K - -sS --fail --retry 2 --max-time 60 --aws-sigv4 aws:amz:auto:s3 -T "$archive/$f" -D - -o /dev/null "https://$host/$bucket/${f// /%20}") || { echo "copy: $f was refused; $n copied"; exit 1; }
  grep -qi "^etag: \"$sum\"" <<< "$said" || { echo "copy: $f arrived damaged; $n copied"; exit 1; }
  echo "$f" >> "$list"; n=$((n + 1))
done < <(cd "$archive" && find . -name '*.gz' -printf '%P\n' | sort | grep -vxFf "$list" || true)
echo "copied $n to Cloudflare"
