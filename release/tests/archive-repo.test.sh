#!/bin/sh
# Cases for release/archive-repo.sh against a small throw-away repository and a
# local directory that stands in for the bucket.
set -u
# shellcheck source=lib.sh
. "$(dirname "$0")/lib.sh"
need_tools minisign git

T=$TMPROOT
mkdir "$T/k" "$T/other"; new_key "$T/other"; new_key "$T/k"
PUB=$T/k/test.pub
N=thu-python

R=$T/repo; mkdir "$R"
cd "$R" || exit 1
git init -q .
git config user.email t@example.invalid; git config user.name t
git config core.hooksPath /dev/null; git config commit.gpgsign false
mkdir -p "a b/chữ"
echo một >"a b/chữ/tệp.txt"; printf '#!/bin/sh\n' >chay.sh; chmod +x chay.sh; ln -s chay.sh lien-ket
printf 'x\n' >.gitignore; echo có >x; git add -f x .; git commit -qm mot
C1=$(git rev-parse HEAD)
echo hai >x; git commit -qam hai

O=$T/out
run archive-repo.sh pack "$N" "$C1" "$O"
check "pack: every file of the commit, checked against it" '[ $rc -eq 0 ] && has "commit $C1, 5 files" && (cd "$O" && sha256sum -c --quiet "$N.tar.gz.sha256")'
mkdir "$T/x"; tar -xzf "$O/$N.tar.gz" -C "$T/x"
check "pack: names, contents, mode and links are kept" '[ "$(cat "$T/x/$N/a b/chữ/tệp.txt")" = một ] && [ "$(cat "$T/x/$N/x")" = có ] && [ -x "$T/x/$N/chay.sh" ] && [ "$(readlink "$T/x/$N/lien-ket")" = chay.sh ]'
cp "$O/$N.tar.gz" "$T/first"
run archive-repo.sh pack "$N" "$C1" "$O"
check "pack: the same commit gives the same bytes" '[ $rc -eq 0 ] && cmp -s "$T/first" "$O/$N.tar.gz"'
run archive-repo.sh pack "$N" khong-co "$O"
check "pack: unknown commit refused" '[ $rc -eq 1 ] && has "no such commit"'
run archive-repo.sh pack "../x" "$C1" "$O"
check "pack: unsafe name refused" '[ $rc -eq 2 ]'
echo "x export-ignore" >.gitattributes; git add .gitattributes; git commit -qm ba
run archive-repo.sh pack thieu HEAD "$T/out2"
check "pack: an archive that lacks a file of the commit fails" '[ $rc -eq 1 ] && has "differs from commit"'

run archive-repo.sh sign "$N" "$C1" "$O" "$T/other/test.pub"
check "sign: a key that is not PUBKEY's stops here" '[ $rc -eq 1 ] && has "NOT VERIFIED"'
run archive-repo.sh sign "$N" "$C1" "$O" "$PUB"
check "sign: signed and verified" '[ $rc -eq 0 ] && has "verified: $N.tar.gz, commit $C1"'

B=$T/bucket; mkdir "$B"
export KHK_STORE="dir:$B"
D=$B/khk/luu-tru
KHK_DRY_RUN=1; export KHK_DRY_RUN
run archive-repo.sh upload "$N" "$O"
check "dry run: prints the plan, writes nothing" '[ $rc -eq 0 ] && has "would put dir://khk/luu-tru/$N.tar.gz " && [ ! -e "$D" ]'
unset KHK_DRY_RUN
run archive-repo.sh upload "$N" "$O"
check "upload: three files, read back" '[ $rc -eq 0 ] && cmp -s "$O/$N.tar.gz" "$D/$N.tar.gz" && [ -f "$D/$N.tar.gz.sha256" ] && [ -f "$D/$N.tar.gz.minisig" ]'
run archive-repo.sh verify "$N" "$D" "$PUB"
check "verify: the copy in the bucket" '[ $rc -eq 0 ]'
run archive-repo.sh upload "$N" "$O"
check "upload: a re-run with the same bytes passes" '[ $rc -eq 0 ] && has "comparing"'
echo changed >"$D/$N.tar.gz"
run archive-repo.sh upload "$N" "$O"
check "upload: a different stored file is never replaced" '[ $rc -eq 1 ] && has "never replaced" && [ "$(cat "$D/$N.tar.gz")" = changed ]'
run archive-repo.sh verify "$N" "$D" "$PUB"
check "verify: a changed copy fails" '[ $rc -eq 1 ]'

finish
