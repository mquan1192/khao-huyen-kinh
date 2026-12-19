#!/bin/sh
# Cases for package.sh, sign.sh and verify-release.sh.
#
#   sign-verify.test.sh [ARCHIVE VERSION]
#
# Without arguments a stand-in binary is packed. With them (the workflow's dry
# run), the built archive is signed with a throw-away key instead.
set -u
# shellcheck source=lib.sh
. "$(dirname "$0")/lib.sh"
need_tools minisign jq

T=$TMPROOT
K=$T/key; mkdir "$K"; new_key "$K"
PUB=$K/test.pub
PUBSTR=$(sed -n 2p "$PUB")
COMMIT=0123456789abcdef0123456789abcdef01234567
NAME=khk-x86_64-linux.tar.gz
ok_tar=0; tar --version 2>/dev/null | grep -q 'GNU tar' && ok_tar=1

if [ $# -eq 2 ]; then
  mkdir "$T/d1"; cp "$1" "$T/d1/$NAME"; V=$2
  (cd "$T/d1" && sha256sum "$NAME" >"$NAME.sha256")
elif [ "$ok_tar" -eq 1 ]; then
  V=0.0.1
  printf '#!/bin/sh\necho khk-web %s\n' "$V" >"$T/web"
  printf '#!/bin/sh\necho khk %s\n' "$V" >"$T/bin"
  export SOURCE_DATE_EPOCH=1700000000
  run package.sh "$V" "$T/web" "$T/bin" "$T/d1"
  check "package: archive written" '[ $rc -eq 0 ] && [ -f "$T/d1/$NAME" ] && [ -f "$T/d1/$NAME.sha256" ]'
  check "package: one top folder with the expected files" 'tar -tzf "$T/d1/$NAME" | LC_ALL=C sort | tr "\n" " " | grep -qx "khk-v0.0.1/ khk-v0.0.1/LICENSE khk-v0.0.1/NOTICE khk-v0.0.1/khk khk-v0.0.1/khk-web khk-v0.0.1/licenses/ khk-v0.0.1/licenses/OFL-Inter.txt khk-v0.0.1/licenses/OFL-Lexend.txt khk-v0.0.1/licenses/OFL-NotoSerif.txt khk-v0.0.1/release/ khk-v0.0.1/release/install.sh khk-v0.0.1/release/khk-web.service khk-v0.0.1/release/khk.env.example khk-v0.0.1/release/prune-releases.sh khk-v0.0.1/release/verify-release.sh "'
  check "package: binaries and scripts are executable" 'tar -tvzf "$T/d1/$NAME" | grep -E "^-rwxr-xr-x .* khk-v0.0.1/(khk|khk-web|release/install.sh)\$" | wc -l | grep -qx " *3"'
  touch "$T/bin" "$T/web"; chmod 0700 "$T/bin"
  ( umask 077; $TEST_SH "$REL/package.sh" "$V" "$T/web" "$T/bin" "$T/d2" >/dev/null 2>&1 )
  check "package: same inputs, same bytes (times and modes differ)" 'cmp -s "$T/d1/$NAME" "$T/d2/$NAME"'
else
  echo "# SKIP package cases: GNU tar not found"
  V=0.0.1; mkdir "$T/d1"; echo stand-in >"$T/d1/$NAME"
  (cd "$T/d1" && sha256sum "$NAME" >"$NAME.sha256")
fi

A=$T/d1/$NAME
SUM=$(cut -d' ' -f1 "$A.sha256")
TC="khk v$V commit=$COMMIT file=$NAME sha256=$SUM"

# Signing.
run sign.sh "$A" "$TC"
check "sign: writes .minisig" '[ $rc -eq 0 ] && [ -f "$A.minisig" ] && grep -q "^trusted comment: $TC\$" "$A.minisig"'
run verify-release.sh "$PUB" "$V" "$A"
check "verify: good archive with the key file" '[ $rc -eq 0 ] && has "verified: $NAME is khk v$V, commit $COMMIT"'
run verify-release.sh "$PUBSTR" "$V" "$A"
check "verify: good archive with the key string" '[ $rc -eq 0 ]'

# Negative cases: each must exit 1.
cp "$A" "$T/flip"; cp "$A.minisig" "$T/flip.minisig"
printf '\377' | dd of="$T/flip" bs=1 seek=40 conv=notrunc 2>/dev/null
printf '\000' | dd of="$T/flip" bs=1 seek=41 conv=notrunc 2>/dev/null
mkdir "$T/f"; cp "$T/flip" "$T/f/$NAME"; cp "$T/flip.minisig" "$T/f/$NAME.minisig"
run verify-release.sh "$PUB" "$V" "$T/f/$NAME"
check "verify: one changed byte fails" '[ $rc -eq 1 ] && ! cmp -s "$A" "$T/f/$NAME"'

mkdir "$T/c"; cp "$A" "$T/c/$NAME"
sed "s/^trusted comment: khk v$V /trusted comment: khk v9.9.9 /" "$A.minisig" >"$T/c/$NAME.minisig"
run verify-release.sh "$PUB" 9.9.9 "$T/c/$NAME"
check "verify: edited trusted comment fails" '[ $rc -eq 1 ] && ! cmp -s "$A.minisig" "$T/c/$NAME.minisig"'

run verify-release.sh "$PUB" 9.9.9 "$A"
check "verify: wrong expected version fails" '[ $rc -eq 1 ] && has "signed for something else"'

run verify-release.sh "$REL/minisign.pub" "$V" "$A"
check "verify: the committed project key rejects a throw-away signature" '[ $rc -eq 1 ]'

mkdir "$T/o"; echo other >"$T/o/other"; cp "$A" "$T/o/$NAME"
$TEST_SH "$REL/sign.sh" "$T/o/other" "$TC" >/dev/null 2>&1
cp "$T/o/other.minisig" "$T/o/$NAME.minisig"
run verify-release.sh "$PUB" "$V" "$T/o/$NAME"
check "verify: signature of another file fails" '[ $rc -eq 1 ]'

mkdir "$T/s"; cp "$A" "$A.minisig" "$T/s/"; echo "0000  $NAME" >"$T/s/$NAME.sha256"
run verify-release.sh "$PUB" "$V" "$T/s/$NAME"
check "verify: a wrong .sha256 beside the archive fails" '[ $rc -eq 1 ]'

mkdir "$T/n"; cp "$A" "$T/n/"
$TEST_SH "$REL/sign.sh" "$T/n/$NAME" "khk v$V commit=abc file=$NAME sha256=$SUM" >/dev/null 2>&1
run verify-release.sh "$PUB" "$V" "$T/n/$NAME"
check "verify: a commit that is not 40 or 64 hex fails" '[ $rc -eq 1 ]'

mkdir "$T/h"; cp "$A" "$T/h/"
C64=abababababababababababababababababababababababababababababababab
$TEST_SH "$REL/sign.sh" "$T/h/$NAME" "khk v$V commit=$C64 file=$NAME sha256=$SUM" >/dev/null 2>&1
run verify-release.sh "$PUB" "$V" "$T/h/$NAME"
check "verify: a SHA-256 commit ID (64 hex) is accepted" '[ $rc -eq 0 ] && has "commit $C64"'

run verify-release.sh "$PUB" "v$V" "$A"
check "verify: VERSION with a v is a usage error" '[ $rc -eq 2 ]'

# The channel file.
mkdir "$T/cur"; : >"$T/cur/current"
run publish.sh make-channel "$T/d1" "$V" "$COMMIT" "$PUB" "$T/cur"
$TEST_SH "$REL/sign.sh" "$T/d1/khk.json" "khk channel=stable version=$V" >/dev/null 2>&1
run verify-release.sh --channel "$T/d1/khk.json" "$PUB" "$V" "$A"
check "verify: archive and channel" '[ $rc -eq 0 ] && has "khk.json points to v$V"'
$TEST_SH "$REL/sign.sh" "$T/d1/khk.json" "khk channel=stable version=9.9.9" >/dev/null 2>&1
run verify-release.sh --channel "$T/d1/khk.json" "$PUB" "$V" "$A"
check "verify: channel signed for another version fails" '[ $rc -eq 1 ]'

# Secrets: wrong password, key without its comment line, CRLF line ends.
rm -f "$T/o/other.minisig"
export MINISIGN_PASSWORD=wrong; run sign.sh "$T/o/other" "x"
check "sign: wrong password fails and writes nothing" '[ $rc -ne 0 ] && [ ! -f "$T/o/other.minisig" ]'
export MINISIGN_PASSWORD="test-$$-pw"
SAVED=$MINISIGN_SECRET_KEY
MINISIGN_SECRET_KEY=$(sed -n 2p "$K/test.key"); export MINISIGN_SECRET_KEY
run sign.sh "$T/o/other" "x"
check "sign: the key line alone is accepted" '[ $rc -eq 0 ] && "$MINISIGN" -V -q -p "$PUB" -x "$T/o/other.minisig" -m "$T/o/other"'
MINISIGN_SECRET_KEY=$(sed 's/$/\r/' "$K/test.key"); export MINISIGN_SECRET_KEY
run sign.sh "$T/o/other" "x"
check "sign: CRLF line ends are accepted" '[ $rc -eq 0 ]'
MINISIGN_SECRET_KEY=$SAVED; export MINISIGN_SECRET_KEY
run sign.sh "$T/o/other" "two
lines"
check "sign: a two-line trusted comment is refused" '[ $rc -eq 2 ]'

# The committed key is the QPlat release key (the same Ed25519 key as mquan1192/qdash).
check "minisign.pub: Ed25519, key ID 74ED188D99090F5E" '[ "$(. "$REL/lib.sh"; key_id "$REL/minisign.pub")" = 74ED188D99090F5E ]'

finish
