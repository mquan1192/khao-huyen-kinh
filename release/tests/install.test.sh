#!/bin/sh
# Cases for release/install.sh: verify, unpack, switch, health, rollback,
# prune. systemctl and curl are stand-ins on PATH: systemctl logs its
# arguments (and fails when $T/restart-fails exists); curl answers the health
# URL with the release the current link points at, unless that version is
# listed in $T/broken.
set -u
# shellcheck source=lib.sh
. "$(dirname "$0")/lib.sh"
need_tools minisign
tar --version 2>/dev/null | grep -q 'GNU tar' || { echo "# SKIP ${0##*/}: GNU tar not found"; exit 0; }

T=$TMPROOT
K=$T/key; mkdir "$K"; new_key "$K"
PUB=$K/test.pub
NAME=khk-x86_64-linux.tar.gz
COMMIT=0123456789abcdef0123456789abcdef01234567
ROOT=$T/opt/khk
export SOURCE_DATE_EPOCH=1700000000

# rel VERSION: a signed stand-in release in $T/src/vVERSION/.
rel() {
  _d=$T/src/v$1
  mkdir -p "$_d" "$T/bin-$1"
  printf '#!/bin/sh\necho khk-web %s\n' "$1" >"$T/bin-$1/khk-web"
  printf '#!/bin/sh\necho khk %s\n' "$1" >"$T/bin-$1/khk"
  $TEST_SH "$REL/package.sh" "$1" "$T/bin-$1/khk-web" "$T/bin-$1/khk" "$_d" >/dev/null
  $TEST_SH "$REL/sign.sh" "$_d/$NAME" \
    "khk v$1 commit=$COMMIT file=$NAME sha256=$(cut -d' ' -f1 "$_d/$NAME.sha256")" >/dev/null
}
for v in 1.0.0 1.1.0 1.2.0 1.3.0 1.4.0; do rel "$v"; done

# Stand-ins for systemctl and curl.
mkdir "$T/fake"
cat >"$T/fake/systemctl" <<EOF
#!/bin/sh
echo "\$*" >>"$T/systemctl.log"
[ ! -e "$T/restart-fails" ]
EOF
cat >"$T/fake/curl" <<EOF
#!/bin/sh
out=""
while [ \$# -gt 0 ]; do
  case \$1 in -o) out=\$2; shift ;; esac
  shift
done
cur=\$(cd "\$(cat "$T/root")/current" 2>/dev/null && pwd -P) || { printf 000; exit 7; }
v=\${cur##*/v}
if grep -qx "\$v" "$T/broken" 2>/dev/null; then printf 000; exit 7; fi
printf '{"ok": true, "api_version": "1", "release": "%s", "auth_required": false}' "\$v" >"\$out"
printf 200
EOF
chmod +x "$T/fake/systemctl" "$T/fake/curl"
: >"$T/broken"
echo "$ROOT" >"$T/root" # the install root the stand-in curl looks at

inst() { # inst VERSION [SOURCE] [extra options...]
  _v=$1; shift
  _s=${1:-$T/src/v$_v}; [ $# -eq 0 ] || shift
  rc=0
  # shellcheck disable=SC2086 # TEST_SH may hold options.
  out=$(PATH="$T/fake:$PATH" $TEST_SH "$REL/install.sh" --root "$ROOT" --wait 2 --pubkey "$PUB" "$@" "$_v" "$_s" 2>&1) || rc=$?
}
cur() { _c=$(cd "$ROOT/current" 2>/dev/null && pwd -P) && printf '%s\n' "${_c##*/}"; }
restarts() { grep -c '^restart khk-web$' "$T/systemctl.log" 2>/dev/null || echo 0; }

# 1. First install.
inst 1.0.0
check "first install: current -> v1.0.0, unit restarted" '[ $rc -eq 0 ] && [ "$(cur)" = v1.0.0 ] && [ -x "$ROOT/releases/v1.0.0/khk-web" ] && [ "$(restarts)" = 1 ] && has "installed v1.0.0"'
check "current is a relative symlink" '[ "$(readlink "$ROOT/current")" = releases/v1.0.0 ]'

# 2. Upgrade.
inst 1.1.0
check "upgrade: current -> v1.1.0, v1.0.0 kept" '[ $rc -eq 0 ] && [ "$(cur)" = v1.1.0 ] && [ -d "$ROOT/releases/v1.0.0" ]'

# 3. Wrong key: nothing unpacked, nothing restarted.
mkdir "$T/k2"; (MINISIGN_PASSWORD=x; printf 'x\nx\n' | "$MINISIGN" -G -E -f -p "$T/k2/o.pub" -s "$T/k2/o.key" >/dev/null 2>&1)
n=$(restarts)
inst 1.2.0 "" --pubkey "$T/k2/o.pub"
check "wrong key: refused before unpacking" '[ $rc -eq 1 ] && [ ! -e "$ROOT/releases/v1.2.0" ] && [ "$(cur)" = v1.1.0 ] && [ "$(restarts)" = "$n" ]'

# 4. Tampered archive: the checksum stops it.
mkdir "$T/bad"; cp "$T/src/v1.2.0/"* "$T/bad/"; printf 'x' >>"$T/bad/$NAME"
inst 1.2.0 "$T/bad"
check "tampered archive: refused" '[ $rc -eq 1 ] && has "SHA-256 does not match" && [ ! -e "$ROOT/releases/v1.2.0" ]'

# 5. Tampered archive with a matching .sha256: the signature stops it.
(cd "$T/bad" && sha256sum "$NAME" >"$NAME.sha256")
inst 1.2.0 "$T/bad"
check "re-hashed tampered archive: signature refuses it" '[ $rc -eq 1 ] && has "signature check failed" && [ ! -e "$ROOT/releases/v1.2.0" ]'

# 6. Archive of another version under this version's name.
inst 1.3.0 "$T/src/v1.2.0"
check "archive signed for another version: refused" '[ $rc -eq 1 ] && [ ! -e "$ROOT/releases/v1.3.0" ] && [ "$(cur)" = v1.1.0 ]'

# 7. Unhealthy release: rolled back to the previous one.
echo 1.2.0 >"$T/broken"; n=$(restarts)
inst 1.2.0
check "unhealthy: rolled back to v1.1.0, restarted twice" '[ $rc -eq 1 ] && [ "$(cur)" = v1.1.0 ] && [ "$(restarts)" = $((n + 2)) ] && has "rolled back" && has "back on v1.1.0 (healthy)" && [ -d "$ROOT/releases/v1.2.0" ]'

# 8. Restart fails: also rolled back.
: >"$T/broken"; : >"$T/restart-fails"
inst 1.2.0
check "restart fails: current back on v1.1.0" '[ $rc -eq 1 ] && [ "$(cur)" = v1.1.0 ] && has "systemctl restart khk-web failed"'
rm -f "$T/restart-fails"

# 9. The same version again after the fix: reuses the identical folder.
inst 1.2.0
check "retry: identical folder reused, now current" '[ $rc -eq 0 ] && has "already unpacked" && [ "$(cur)" = v1.2.0 ]'

# 10. A folder with the same name but other content is refused.
mkdir -p "$ROOT/releases/v1.3.0"; echo other >"$ROOT/releases/v1.3.0/khk-web"
inst 1.3.0
check "different folder with the same name: refused" '[ $rc -eq 1 ] && has "differs" && [ "$(cur)" = v1.2.0 ]'
rm -rf "$ROOT/releases/v1.3.0"

# 11. Prune after a good install: current + 2 kept.
inst 1.3.0
inst 1.4.0
check "prune: v1.4.0 current, v1.3.0 and v1.2.0 kept, older removed" '[ $rc -eq 0 ] && [ "$(cur)" = v1.4.0 ] && [ -d "$ROOT/releases/v1.3.0" ] && [ -d "$ROOT/releases/v1.2.0" ] && [ ! -e "$ROOT/releases/v1.1.0" ] && [ ! -e "$ROOT/releases/v1.0.0" ] && has "deleted v1.1.0"'

# 12. First install that is unhealthy: nothing to go back to.
R2=$T/opt2; echo 1.0.0 >"$T/broken"; echo "$R2" >"$T/root"
rc=0; out=$(PATH="$T/fake:$PATH" $TEST_SH "$REL/install.sh" --root "$R2" --wait 1 --pubkey "$PUB" 1.0.0 "$T/src/v1.0.0" 2>&1) || rc=$?
check "unhealthy first install: exit 1, no previous release" '[ $rc -eq 1 ] && has "no previous release"'
: >"$T/broken"; echo "$ROOT" >"$T/root"

# 13. Usage errors and refusals (exit 2).
inst v1.0.0
check "VERSION with a v: usage error" '[ $rc -eq 2 ]'
inst 1.0.0 "http://example.invalid/khk/v1.0.0/"
check "plain http source: refused" '[ $rc -eq 2 ]'
rc=0; out=$($TEST_SH "$REL/install.sh" 1.0.0 "$T/src/v1.0.0" 2>&1) || rc=$?
check "missing --pubkey: usage error" '[ $rc -eq 2 ]'
inst 1.0.0 "" --keep-previous 0
check "--keep-previous 0: usage error" '[ $rc -eq 2 ]'
mkdir -p "$T/opt3/current"
rc=0; out=$(PATH="$T/fake:$PATH" $TEST_SH "$REL/install.sh" --root "$T/opt3" --pubkey "$PUB" 1.0.0 "$T/src/v1.0.0" 2>&1) || rc=$?
check "current is a directory: refused" '[ $rc -eq 2 ] && [ -d "$T/opt3/current" ]'
mkdir "$ROOT/.install.lock"
inst 1.4.0
check "a second install at the same time: refused" '[ $rc -eq 2 ] && has "another install"'
rmdir "$ROOT/.install.lock"
run install.sh --help
check "--help" '[ $rc -eq 0 ] && has "install.sh [OPTIONS] --pubkey KEY VERSION SOURCE"'

finish
