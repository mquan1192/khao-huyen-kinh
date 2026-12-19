#!/bin/sh
# Cases for release/publish.sh against a local directory that stands in for
# the bucket: the order of a release and its refusals.
set -u
# shellcheck source=lib.sh
. "$(dirname "$0")/lib.sh"
need_tools minisign jq

T=$TMPROOT
mkdir "$T/k"; new_key "$T/k"
PUB=$T/k/test.pub
COMMIT=0123456789abcdef0123456789abcdef01234567
NAME=khk-x86_64-linux.tar.gz

# A stand-in dist for v0.8.0 (no GNU tar needed: a tiny tar made by hand).
mkdir -p "$T/src/khk-v0.8.0" "$T/dist"
echo bin >"$T/src/khk-v0.8.0/khk-web"
(cd "$T/src" && tar -cf - khk-v0.8.0 | gzip -n >"$T/dist/$NAME")
(cd "$T/dist" && sha256sum "$NAME" >"$NAME.sha256")

B=$T/bucket; mkdir "$B"
export KHK_STORE="dir:$B"
$TEST_SH "$REL/tests/seed-bucket.sh" "$B" "$PUB" 0.7.0 0.6.0 0.1.0 0.2.0 0.3.0 0.4.0 0.5.0 0.6.0 0.7.0

run publish.sh check-dist "$T/dist" 0.8.0
check "check-dist: good" '[ $rc -eq 0 ]'
run publish.sh check-dist "$T/dist" 0.9.0
check "check-dist: wrong top folder fails" '[ $rc -eq 1 ]'

run publish.sh fetch-channel "$PUB" "$T/cur"
check "fetch-channel: reads and verifies" '[ $rc -eq 0 ] && [ "$(cat "$T/cur/current")" = "0.7.0 0.6.0" ]'
run publish.sh fetch-channel "$REL/minisign.pub" "$T/cur-bad"
check "fetch-channel: a channel that does not verify stops the release" '[ $rc -eq 1 ]'

run publish.sh make-channel "$T/dist" 0.8.0 "$COMMIT" "$PUB" "$T/cur"
check "make-channel: previous is the old channel version" '[ $rc -eq 0 ] && [ "$(jq -r .previous "$T/dist/khk.json")" = 0.7.0 ] && [ "$(jq -r ".files[0].path" "$T/dist/khk.json")" = "khk/v0.8.0/$NAME" ] && [ "$(jq -r ".files[0].sha256" "$T/dist/khk.json")" = "$(cut -d" " -f1 "$T/dist/$NAME.sha256")" ]'
run publish.sh make-channel "$T/dist" 0.8.0 abc "$PUB" "$T/cur"
check "make-channel: short commit refused" '[ $rc -eq 2 ]'
run publish.sh make-channel "$T/dist" 0.8.0 "abababababababababababababababababababababababababababababababab" "$PUB" "$T/cur"
check "make-channel: a SHA-256 commit ID is accepted" '[ $rc -eq 0 ]'

run publish.sh sign "$T/dist" 0.8.0 "$COMMIT" "$REL/minisign.pub" "$T/cur"
check "sign: a key that is not PUBKEY's stops the release" '[ $rc -eq 1 ] && has "NOT VERIFIED"'
run publish.sh sign "$T/dist" 0.8.0 "$COMMIT" "$PUB" "$T/cur"
check "sign: archive and channel signed and verified" '[ $rc -eq 0 ] && has "verified: khk.json points to v0.8.0"'

export KHK_DRY_RUN=1
run publish.sh upload-version "$T/dist" 0.8.0
check "dry run: upload-version prints the plan, writes nothing" '[ $rc -eq 0 ] && has "would put dir://khk/v0.8.0/$NAME " && has "skip    $NAME.sigstore.json" && [ ! -e "$B/khk/v0.8.0" ]'
run publish.sh upload-channel "$T/dist" 0.8.0 "$PUB"
check "dry run: upload-channel writes nothing" '[ $rc -eq 0 ] && has "would put dir://channels/khk.json " && [ "$(jq -r .version "$B/channels/khk.json")" = 0.7.0 ]'
unset KHK_DRY_RUN

run publish.sh upload-version "$T/dist" 0.8.0
check "upload-version: three files, read back" '[ $rc -eq 0 ] && cmp -s "$T/dist/$NAME" "$B/khk/v0.8.0/$NAME" && [ -f "$B/khk/v0.8.0/$NAME.minisig" ] && has "read back"'
run publish.sh upload-version "$T/dist" 0.8.0
check "upload-version: a re-run with the same bytes passes" '[ $rc -eq 0 ] && has "exists  khk/v0.8.0/$NAME"'
cp "$B/khk/v0.8.0/$NAME.sha256" "$T/saved.sha256"; echo changed >"$B/khk/v0.8.0/$NAME.sha256"
run publish.sh upload-version "$T/dist" 0.8.0
check "upload-version: a different published file is never replaced" '[ $rc -eq 1 ] && has "never replaced" && [ "$(cat "$B/khk/v0.8.0/$NAME.sha256")" = changed ]'
cp "$T/saved.sha256" "$B/khk/v0.8.0/$NAME.sha256"

run publish.sh upload-channel "$T/dist" 0.8.0 "$PUB"
check "upload-channel: the bucket channel now names 0.8.0 and verifies" '[ $rc -eq 0 ] && has "channel now points to v0.8.0" && "$MINISIGN" -Vq -p "$PUB" -m "$B/channels/khk.json"'
run publish.sh upload-channel "$T/dist" 0.9.0 "$PUB"
check "upload-channel: a channel file for another version is refused" '[ $rc -eq 1 ]'

run prune-r2.sh --apply --pubkey "$PUB" --uploaded 0.8.0
check "prune after the release: three oldest go" '[ $rc -eq 0 ] && [ ! -e "$B/khk/v0.3.0" ] && [ ! -e "$B/khk/v0.1.0" ] && [ -d "$B/khk/v0.4.0" ] && [ -d "$B/khk/v0.8.0" ]'

# A lower version (a backport) uploads its files but never moves the channel.
run publish.sh fetch-channel "$PUB" "$T/cur2"
run publish.sh make-channel "$T/dist" 0.7.5 "$COMMIT" "$PUB" "$T/cur2"
check "make-channel: lower version does not move the channel" '[ $rc -eq 0 ] && [ -f "$T/dist/channel.skip" ] && [ ! -f "$T/dist/khk.json" ]'
run publish.sh upload-channel "$T/dist" 0.7.5 "$PUB"
check "upload-channel: skipped, channel unchanged" '[ $rc -eq 0 ] && has "channel not moved" && [ "$(jq -r .version "$B/channels/khk.json")" = 0.8.0 ]'

# First release: empty bucket.
mkdir "$T/empty"; export KHK_STORE="dir:$T/empty"
run publish.sh fetch-channel "$PUB" "$T/cur3"
check "fetch-channel: empty bucket means first release" '[ $rc -eq 0 ] && [ ! -s "$T/cur3/current" ]'
run publish.sh make-channel "$T/dist" 0.8.0 "$COMMIT" "$PUB" "$T/cur3"
check "make-channel: first release has previous null" '[ $rc -eq 0 ] && [ "$(jq -r .previous "$T/dist/khk.json")" = null ]'

export KHK_STORE=nowhere
run publish.sh upload-version "$T/dist" 0.8.0
check "unknown store refused" '[ $rc -eq 2 ]'

finish
