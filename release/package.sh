#!/bin/sh
# package.sh: pack the khk release archive reproducibly (docs/rust/PHAT_HANH.md).
# Adapted from mquan1192/qdash release/package.sh (Apache-2.0).
#
#   SOURCE_DATE_EPOCH=... package.sh VERSION KHK_WEB_BINARY KHK_BINARY OUTDIR
#
# Writes OUTDIR/khk-x86_64-linux.tar.gz (one top directory khk-vVERSION/) and
# OUTDIR/khk-x86_64-linux.tar.gz.sha256. Same inputs, same bytes: names
# sorted, fixed time, owner 0, ustar, gzip without a name or time stamp.
# Needs GNU tar.
#
# khk-vVERSION/
#   khk-web, khk                  the two static binaries (web/static is inside khk-web)
#   LICENSE, NOTICE               Apache-2.0 and the notice of this repository
#   licenses/OFL-*.txt            font licences (the fonts are embedded in khk-web)
#   release/install.sh            host install with rollback
#   release/verify-release.sh     offline signature check
#   release/prune-releases.sh     old release folders on the host
#   release/khk-web.service       systemd unit template
#   release/khk.env.example       example of /etc/khk/khk.env
set -eu

PROG=package.sh
die() { printf '%s: %s\n' "$PROG" "$1" >&2; exit 2; }

[ $# -eq 4 ] || die "usage: package.sh VERSION KHK_WEB_BINARY KHK_BINARY OUTDIR"
version=$1 web=$2 cli=$3 out=$4
case $version in *[!0-9.]* | '') die "VERSION must look like 1.2.3: $version" ;; esac
[ -f "$web" ] || die "no such binary: $web"
[ -f "$cli" ] || die "no such binary: $cli"
[ -n "${SOURCE_DATE_EPOCH:-}" ] || die "SOURCE_DATE_EPOCH is not set"
root=$(cd "$(dirname "$0")/.." && pwd -P)
name=khk-x86_64-linux.tar.gz
top=khk-v$version

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir -p "$stage/$top/release" "$stage/$top/licenses"
cp "$web" "$stage/$top/khk-web"
cp "$cli" "$stage/$top/khk"
cp "$root/LICENSE" "$root/NOTICE" "$stage/$top/"
cp "$root/web/static/assets/fonts/OFL-Inter.txt" "$root/web/static/fonts/OFL-Lexend.txt" \
  "$root/web/static/fonts/OFL-NotoSerif.txt" "$stage/$top/licenses/"
cp "$root/release/install.sh" "$root/release/verify-release.sh" "$root/release/prune-releases.sh" \
  "$root/release/khk-web.service" "$root/release/khk.env.example" "$stage/$top/release/"
find "$stage/$top" -type d -exec chmod 0755 {} +
find "$stage/$top" -type f -exec chmod 0644 {} +
chmod 0755 "$stage/$top/khk-web" "$stage/$top/khk" "$stage/$top/release/install.sh" \
  "$stage/$top/release/prune-releases.sh" "$stage/$top/release/verify-release.sh"

mkdir -p "$out"
LC_ALL=C tar --sort=name --mtime="@$SOURCE_DATE_EPOCH" --owner=0 --group=0 --numeric-owner \
  --format=ustar --mode=go-w -C "$stage" -cf - "$top" | gzip -n -9 >"$out/$name"
(cd "$out" && sha256sum "$name" >"$name.sha256")
printf 'packed %s/%s: %s\n' "$out" "$name" "$(cut -d' ' -f1 "$out/$name.sha256")"
