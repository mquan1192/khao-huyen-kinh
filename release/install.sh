#!/bin/sh
# install.sh: install one signed khk release on this host and switch to it.
#
#   install.sh [OPTIONS] --pubkey KEY VERSION SOURCE
#
# VERSION  the version to install, X.Y.Z (the tag without "v").
# SOURCE   a folder holding khk-x86_64-linux.tar.gz with its .sha256 and
#          .minisig, or an https:// URL of the folder that holds them (for
#          example khk/vX.Y.Z/ of the release bucket).
# KEY      the minisign public key string (second line of release/minisign.pub)
#          or the path of a copy kept on this host. Never take it from SOURCE.
#
# Options:
#   --root DIR          install root, default /opt/khk: DIR/releases/vX.Y.Z
#                       and the symlink DIR/current
#   --unit NAME         systemd unit to restart, default khk-web
#   --health URL        default http://127.0.0.1:8787/api/health
#   --wait SECONDS      how long to wait for the health check, default 30
#   --keep-previous N   older releases kept beside current, default 2
#
# Steps: fetch, check SHA-256 and the minisign signature (verify-release.sh),
# unpack into DIR/releases/vX.Y.Z, point DIR/current at it, restart the unit,
# wait until URL answers 200 with "release": "X.Y.Z", then remove old
# releases (prune-releases.sh: current + N kept). When the new release does
# not answer in time, DIR/current goes back to the previous release, the unit
# is restarted again and the script exits 1; the new folder stays for a look.
#
# Run as root. Needs POSIX sh, GNU coreutils (mv -T), tar, sha256sum,
# minisign 0.11 or later, curl and systemctl. Exit 0 installed, 1 failed
# (rolled back when there was a previous release), 2 usage error or refused.
# See docs/rust/PHAT_HANH.md.
set -eu

PROG=install.sh
ARCHIVE=khk-x86_64-linux.tar.gz
say() { printf '%s: %s\n' "$PROG" "$*"; }
die() { printf '%s: %s\n' "$PROG" "$1" >&2; exit 2; }
fail() { printf '%s: FAILED: %s\n' "$PROG" "$1" >&2; exit 1; }

root=/opt/khk unit=khk-web health=http://127.0.0.1:8787/api/health wait=30 keep=2 pub=""
while [ $# -gt 0 ]; do
  case $1 in
    --root | --unit | --health | --wait | --keep-previous | --pubkey)
      [ $# -ge 2 ] || die "$1 needs a value"
      case $1 in
        --root) root=$2 ;;
        --unit) unit=$2 ;;
        --health) health=$2 ;;
        --wait) wait=$2 ;;
        --keep-previous) keep=$2 ;;
        --pubkey) pub=$2 ;;
      esac
      shift 2 ;;
    -h | --help) sed -n '2,32p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    --) shift; break ;;
    -*) die "unknown option: $1" ;;
    *) break ;;
  esac
done
[ $# -eq 2 ] || die "usage: install.sh [OPTIONS] --pubkey KEY VERSION SOURCE (see --help)"
version=$1 src=$2

is_num() {
  case $1 in '' | *[!0-9]*) return 1 ;; 0) return 0 ;; 0*) return 1 ;; esac
  [ "${#1}" -le 9 ]
}
case $version in *[!0-9.]* | *.*.*.* | .* | *.) die "VERSION must look like 1.2.3: $version" ;; *.*.*) ;; *) die "VERSION must look like 1.2.3: $version" ;; esac
_r=${version#*.}
{ is_num "${version%%.*}" && is_num "${_r%%.*}" && is_num "${_r#*.}"; } || die "VERSION must look like 1.2.3: $version"
[ -n "$pub" ] || die "--pubkey is required (the key string from release/minisign.pub, or its path)"
is_num "$wait" || die "--wait must be a number of seconds"
{ is_num "$keep" && [ "$keep" -ge 1 ]; } || die "--keep-previous must be a number, at least 1"
case $src in
  https://*) ;;
  *://*) die "SOURCE must be a folder or an https:// URL: $src" ;;
  *) [ -d "$src" ] || die "no such folder: $src" ;;
esac
case $root in /*) ;; *) die "--root must be an absolute path: $root" ;; esac
[ "$root" != / ] || die "--root must not be /"

here=$(cd "$(dirname "$0")" && pwd -P)
[ -f "$here/verify-release.sh" ] || die "verify-release.sh must lie beside install.sh"
[ -f "$here/prune-releases.sh" ] || die "prune-releases.sh must lie beside install.sh"
name=v$version
releases=$root/releases
dest=$releases/$name
link=$root/current
if [ -e "$link" ] && [ ! -L "$link" ]; then die "$link exists and is not a symlink; refusing to replace it"; fi

mkdir -p "$releases"
lock=$root/.install.lock
mkdir "$lock" 2>/dev/null || die "another install is running (or a stale lock: remove $lock if none is)"
work=$(mktemp -d "${TMPDIR:-/tmp}/khk-install.XXXXXX")
trap 'rm -rf "$work"; rmdir "$lock" 2>/dev/null || true' EXIT
trap 'exit 1' HUP INT TERM

# 1. Fetch the archive, its checksum and its signature.
for f in "$ARCHIVE" "$ARCHIVE.sha256" "$ARCHIVE.minisig"; do
  case $src in
    https://*) curl --proto '=https' --tlsv1.2 -fsSL --retry 3 -o "$work/$f" "${src%/}/$f" || fail "download failed: ${src%/}/$f" ;;
    *) cp "$src/$f" "$work/$f" || fail "missing $src/$f" ;;
  esac
done

# 2. Verify: checksum, then signature, version and file name (verify-release.sh).
(cd "$work" && sha256sum -c --quiet "$ARCHIVE.sha256") || fail "SHA-256 does not match"
sh "$here/verify-release.sh" "$pub" "$version" "$work/$ARCHIVE" || fail "signature check failed; nothing was installed"

# 3. Unpack into releases/vX.Y.Z (one top folder khk-vX.Y.Z/, nothing outside it).
top=khk-$name
bad=$(tar -tzf "$work/$ARCHIVE" | grep -v "^$top/" | sed -n 1p) || true
[ -z "$bad" ] || fail "archive entry outside $top/: $bad"
if tar -tzf "$work/$ARCHIVE" | grep -q '\(^\|/\)\.\.\(/\|$\)'; then fail "archive entry with ..: refused"; fi
mkdir "$work/x"
tar -xzf "$work/$ARCHIVE" --no-same-owner -C "$work/x" || fail "unpack failed"
[ -x "$work/x/$top/khk-web" ] || fail "the archive has no khk-web"
if [ -e "$dest" ]; then
  # A re-run, or the version comes back after a rollback: keep it only when identical.
  diff -r "$work/x/$top" "$dest" >/dev/null 2>&1 || fail "$dest exists and differs from this archive; move it away first"
  say "already unpacked: $dest"
else
  stage=$releases/.$name.tmp
  rm -rf "$stage"
  mv "$work/x/$top" "$stage" || fail "could not move the release into $releases"
  mv "$stage" "$dest" || fail "could not create $dest"
  say "unpacked $dest"
fi

# 4. Switch, restart, wait for health.
prev=""
if [ -L "$link" ]; then
  prev=$(cd "$link" 2>/dev/null && pwd -P) || prev=""
fi

switch() { # switch NAME: point current at releases/NAME in one rename.
  ln -sfn "releases/$1" "$root/.current.new" && mv -T -f "$root/.current.new" "$link"
}

healthy() { # healthy EXPECTED_RELEASE_OR_EMPTY
  _i=0
  while [ "$_i" -lt "$wait" ]; do
    _code=$(curl -sS --max-time 3 -o "$work/health" -w '%{http_code}' "$health" 2>/dev/null) || _code=000
    if [ "$_code" = 200 ]; then
      [ -n "$1" ] || return 0
      if grep -Eq "\"release\": *\"$(printf '%s' "$1" | sed 's/\./\\./g')\"" "$work/health"; then return 0; fi
    fi
    sleep 1
    _i=$((_i + 1))
  done
  return 1
}

switch "$name" || fail "could not switch $link"
say "current -> releases/$name"
ok=0
if systemctl restart "$unit"; then
  if healthy "$version"; then ok=1; else say "$health did not answer 200 with release $version within ${wait}s"; fi
else
  say "systemctl restart $unit failed"
fi

if [ "$ok" -ne 1 ]; then
  if [ -z "$prev" ] || [ "$prev" = "$dest" ]; then
    fail "v$version is not healthy and there is no previous release to go back to; check: journalctl -u $unit"
  fi
  pname=${prev##*/}
  switch "$pname" || fail "ROLLBACK FAILED: could not point $link back to releases/$pname"
  say "rolled back: current -> releases/$pname"
  systemctl restart "$unit" || fail "rolled back to $pname, but systemctl restart $unit failed"
  if healthy ""; then
    fail "v$version was not healthy; back on $pname (healthy). $dest is kept for a look"
  fi
  fail "v$version was not healthy; back on $pname, which does not answer either"
fi
say "installed v$version: $health answers 200"

# 5. Old releases: current + N kept (prune-releases.sh never touches current).
if ! sh "$here/prune-releases.sh" --apply --keep-previous "$keep" --current "$link" "$releases"; then
  say "warning: prune-releases.sh failed; the install itself succeeded"
fi
