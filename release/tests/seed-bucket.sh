#!/bin/sh
# seed-bucket.sh: fill a local directory that stands in for the release bucket
# (KHK_STORE=dir:DIR), for tests and the workflow's dry run.
#
#   seed-bucket.sh DIR PUBKEY CHANNEL PREVIOUS VERSION...
#
# Every VERSION (X.Y.Z) gets khk/vX.Y.Z/ with stand-in files. CHANNEL (or
# "none") becomes channels/khk.json, signed with sign.sh (MINISIGN_SECRET_KEY,
# MINISIGN_PASSWORD), PREVIOUS ("null" for none) its "previous". Also adds
# entries the prune must leave alone: a loose key under khk/, a pre-release
# folder and a key outside khk/.
set -eu

[ $# -ge 4 ] || { echo "usage: seed-bucket.sh DIR PUBKEY CHANNEL PREVIOUS VERSION..." >&2; exit 2; }
dir=$1 pub=$2 chan=$3 prev=$4
shift 4
rel=$(cd "$(dirname "$0")/.." && pwd -P)
# shellcheck source=../lib.sh
. "$rel/lib.sh"

mkdir -p "$dir/khk" "$dir/channels" "$dir/other"
for v in "$@"; do
  mkdir -p "$dir/khk/v$v"
  printf 'stand-in archive %s\n' "$v" >"$dir/khk/v$v/$ARCHIVE_NAME"
  printf '0  %s\n' "$ARCHIVE_NAME" >"$dir/khk/v$v/$ARCHIVE_NAME.sha256"
  printf 'stand-in signature\n' >"$dir/khk/v$v/$ARCHIVE_NAME.minisig"
done
mkdir -p "$dir/khk/v1.0.0-rc1"
echo pre-release >"$dir/khk/v1.0.0-rc1/$ARCHIVE_NAME"
echo loose >"$dir/khk/README.txt"
echo untouched >"$dir/other/keep.txt"

[ "$chan" != none ] || exit 0
if [ "$prev" = null ]; then pj=null; else pj="\"$prev\""; fi
jq -n --arg v "$chan" --argjson prev "$pj" --arg kid "$(key_id "$pub")" --arg name "$ARCHIVE_NAME" \
  '{schema: 1, name: "khk", channel: "stable", version: $v, tag: ("v" + $v),
    commit: "0000000000000000000000000000000000000000", released_at: "2026-01-01T00:00:00Z",
    previous: $prev, minisign_key_id: $kid,
    files: [{name: $name, path: ("khk/v" + $v + "/" + $name), size: 0, sha256: ""}]}' \
  >"$dir/channels/khk.json"
"$rel/sign.sh" "$dir/channels/khk.json" "khk channel=stable version=$chan" >/dev/null
