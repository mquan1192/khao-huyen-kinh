#!/bin/sh
# archive-repo.sh: pack one commit of this repository and keep it in the
# release bucket under khk/luu-tru/ (docs/rust/PHAT_HANH.md, section 9).
#
#   archive-repo.sh pack   NAME COMMIT OUTDIR
#   archive-repo.sh sign   NAME COMMIT OUTDIR PUBKEY
#   archive-repo.sh upload NAME OUTDIR
#   archive-repo.sh verify NAME OUTDIR PUBKEY
#
# NAME is lower case letters, digits and "-". OUTDIR gets NAME.tar.gz (one top
# folder, NAME/), NAME.tar.gz.sha256 and, from sign, NAME.tar.gz.minisig.
# pack unpacks its own archive again and compares every file with the commit.
# upload writes each file once and reads it back; a file that is already in
# the bucket is never replaced. prune-r2.sh leaves khk/luu-tru/ alone.
# Storage: KHK_STORE (see lib.sh). Exit 0 done, 1 error, 2 usage.
set -eu

PROG=archive-repo.sh
here=$(cd "$(dirname "$0")" && pwd -P)
# shellcheck source=lib.sh
. "$here/lib.sh"
ARCHIVE_PREFIX=${VERSIONS_PREFIX}luu-tru/

need_name() {
  case $1 in '' | -* | *[!a-z0-9-]*) usage_error "NAME must be lower case letters, digits and '-': $1" ;; esac
}

full_commit() { git rev-parse --verify --quiet "$1^{commit}" || fail "no such commit: $1"; }

cmd_pack() {
  [ $# -eq 3 ] || usage_error "usage: archive-repo.sh pack NAME COMMIT OUTDIR"
  need_name "$1"
  _commit=$(full_commit "$2")
  mkdir -p "$3"
  _out=$(cd "$3" && pwd -P)
  _file=$_out/$1.tar.gz
  _work=$(mktemp -d)
  trap 'rm -rf "$_work"' EXIT
  git archive --format=tar --prefix="$1/" "$_commit" >"$_work/a.tar" || fail "git archive failed"
  gzip -9 -n <"$_work/a.tar" >"$_file"
  (cd "$_out" && sha256sum "$1.tar.gz" >"$1.tar.gz.sha256")

  # Unpack what will be uploaded and let git compare it with the commit.
  mkdir "$_work/x"
  tar -xzf "$_file" -C "$_work/x" || fail "the archive does not unpack"
  _git=$(git rev-parse --absolute-git-dir)
  GIT_INDEX_FILE=$_work/index
  export GIT_INDEX_FILE
  git --git-dir="$_git" --work-tree="$_work/x/$1" read-tree "$_commit"
  _diff=$(git --git-dir="$_git" --work-tree="$_work/x/$1" -c core.fileMode=true status --porcelain --untracked-files=all --ignored) ||
    fail "could not compare the archive with the commit"
  unset GIT_INDEX_FILE
  _changes=$(printf '%s\n' "$_diff" | grep -v '^[A-Z]  ' | sed '/^$/d' || true)
  [ -z "$_changes" ] || { printf '%s\n' "$_changes" | sed -n 1,20p >&2; fail "the archive differs from commit $_commit"; }
  _n=$(git ls-tree -r --name-only "$_commit" | wc -l | tr -d ' ')
  _m=$(find "$_work/x/$1" ! -type d | wc -l | tr -d ' ')
  [ "$_n" = "$_m" ] || fail "the archive holds $_m files, the commit $_n"
  say "packed $1.tar.gz: commit $_commit, $_n files, $(size_of "$_file") bytes, sha256 $(sha256_of "$_file")"
}

comment_of() { say "khk-archive $1 commit=$2 file=$1.tar.gz sha256=$3"; }

cmd_sign() {
  [ $# -eq 4 ] || usage_error "usage: archive-repo.sh sign NAME COMMIT OUTDIR PUBKEY"
  need_name "$1"
  _commit=$(full_commit "$2")
  "$here/sign.sh" "$3/$1.tar.gz" "$(comment_of "$1" "$_commit" "$(sha256_of "$3/$1.tar.gz")")"
  cmd_verify "$1" "$3" "$4"
}

cmd_verify() {
  [ $# -eq 3 ] || usage_error "usage: archive-repo.sh verify NAME OUTDIR PUBKEY"
  need_name "$1"
  _f=$2/$1.tar.gz
  (cd "$2" && sha256sum -c --quiet "$1.tar.gz.sha256") || fail "checksum mismatch: $1.tar.gz"
  _tc=$("$MINISIGN" -Q -V -H -p "$3" -x "$_f.minisig" -m "$_f" 2>/dev/null) || fail "NOT VERIFIED: the signature does not verify with this key"
  _c=${_tc#"khk-archive $1 commit="}
  _c=${_c%%' '*}
  case $_c in '' | *[!0-9a-f]*) fail "NOT VERIFIED: signed for something else: $_tc" ;; esac
  [ "$_tc" = "$(comment_of "$1" "$_c" "$(sha256_of "$_f")")" ] || fail "NOT VERIFIED: signed for something else: $_tc"
  say "verified: $1.tar.gz, commit $_c, sha256 $(sha256_of "$_f")"
}

cmd_upload() {
  [ $# -eq 2 ] || usage_error "usage: archive-repo.sh upload NAME OUTDIR"
  need_name "$1"
  for _f in "$1.tar.gz" "$1.tar.gz.sha256" "$1.tar.gz.minisig"; do
    [ -f "$2/$_f" ] || fail "missing $2/$_f"
  done
  store_init
  for _f in "$1.tar.gz" "$1.tar.gz.sha256" "$1.tar.gz.minisig"; do
    put_checked "$ARCHIVE_PREFIX$_f" "$2/$_f" once
  done
}

[ $# -ge 1 ] || usage_error "usage: archive-repo.sh COMMAND ... (see the head of this file)"
cmd=$1; shift
case $cmd in
  pack) cmd_pack "$@" ;;
  sign) cmd_sign "$@" ;;
  upload) cmd_upload "$@" ;;
  verify) cmd_verify "$@" ;;
  -h | --help) sed -n '2,16p' "$0" | sed 's/^# \{0,1\}//' ;;
  *) usage_error "unknown command: $cmd" ;;
esac
