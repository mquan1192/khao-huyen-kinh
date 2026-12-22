# lib.sh: helpers shared by publish.sh, prune-r2.sh and archive-repo.sh.
# POSIX sh; sourced, never run. See docs/rust/PHAT_HANH.md.
#
# Storage is chosen by KHK_STORE:
#   s3        the R2 bucket through the S3 API (aws CLI). Needs R2_ACCOUNT_ID,
#             R2_ACCESS_KEY_ID, R2_SECRET_ACCESS_KEY and R2_BUCKET.
#   dir:PATH  a local directory that stands in for the bucket (tests, dry run).
# KHK_DRY_RUN=1 turns every write and delete into a printed "would ..." line;
# reads still happen.

# shellcheck disable=SC2034 # used by the scripts that source this file
ARCHIVE_NAME=khk-x86_64-linux.tar.gz
CHANNEL_KEY=channels/khk.json
VERSIONS_PREFIX=khk/
MINISIGN=${MINISIGN:-minisign}

say() { printf '%s\n' "$*"; }
warn() { printf '%s: %s\n' "${PROG:-release}" "$*" >&2; }
fail() { warn "$*"; exit 1; }
usage_error() { warn "$*"; exit 2; }

dry_run() { [ "${KHK_DRY_RUN:-0}" = 1 ]; }

# is_num N: decimal without leading zero, at most 9 digits.
is_num() {
  case $1 in '' | *[!0-9]*) return 1 ;; 0) return 0 ;; 0*) return 1 ;; esac
  [ "${#1}" -le 9 ]
}

# is_semver X.Y.Z: exactly three numbers, nothing else (no "v", no suffix).
is_semver() {
  case $1 in *[!0-9.]* | *.*.*.* | .* | *.) return 1 ;; *.*.*) ;; *) return 1 ;; esac
  _r=${1#*.}
  is_num "${1%%.*}" && is_num "${_r%%.*}" && is_num "${_r#*.}"
}

# version_cmp A B: prints -1, 0 or 1 by numeric order of X.Y.Z.
version_cmp() {
  _a=$1 _b=$2
  for _i in 1 2 3; do
    _x=${_a%%.*} _y=${_b%%.*}
    if [ "$_x" -lt "$_y" ]; then say -1; return 0; fi
    if [ "$_x" -gt "$_y" ]; then say 1; return 0; fi
    _a=${_a#*.} _b=${_b#*.}
  done
  say 0
}

version_gt() { [ "$(version_cmp "$1" "$2")" = 1 ]; }

sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d' ' -f1
  else shasum -a 256 "$1" | cut -d' ' -f1; fi
}

size_of() { wc -c <"$1" | tr -d ' '; }

# key_id PUBKEY_FILE: the key ID minisign prints (16 hex digits, upper case).
# Fails unless the key is Ed25519 ("Ed"): older verifiers know no other kind.
key_id() {
  _hex=$(sed -n 2p "$1" | base64 -d 2>/dev/null | od -An -tx1 -N10 | tr -d ' \n')
  case $_hex in 4564????????????????) ;; *) return 1 ;; esac
  printf '%s\n' "${_hex#4564}" | awk '{ for (i = length($0) - 1; i >= 1; i -= 2) printf "%s", toupper(substr($0, i, 2)); print "" }'
}

content_type() {
  case $1 in
    *.tar.gz) say application/gzip ;;
    *.json) say application/json ;;
    *) say 'text/plain; charset=utf-8' ;;
  esac
}

# ---- storage -------------------------------------------------------------

store_init() {
  case ${KHK_STORE:-} in
    s3)
      for _v in R2_ACCOUNT_ID R2_ACCESS_KEY_ID R2_SECRET_ACCESS_KEY R2_BUCKET; do
        eval "_val=\${$_v:-}"
        [ -n "$_val" ] || fail "$_v is not set (names only are printed)"
      done
      command -v aws >/dev/null 2>&1 || fail "the aws program is missing"
      command -v jq >/dev/null 2>&1 || fail "the jq program is missing"
      export AWS_ACCESS_KEY_ID="$R2_ACCESS_KEY_ID" AWS_SECRET_ACCESS_KEY="$R2_SECRET_ACCESS_KEY"
      export AWS_DEFAULT_REGION=auto AWS_EC2_METADATA_DISABLED=true AWS_PAGER=""
      # Optional CRC checksums are off: every object is checked by SHA-256
      # after upload anyway.
      export AWS_REQUEST_CHECKSUM_CALCULATION=when_required AWS_RESPONSE_CHECKSUM_VALIDATION=when_required
      STORE_ERR=$(mktemp)
      ;;
    dir:?*)
      STORE_DIR=${KHK_STORE#dir:}
      [ -d "$STORE_DIR" ] || fail "store directory missing: $STORE_DIR"
      ;;
    *) usage_error "KHK_STORE must be s3 or dir:PATH" ;;
  esac
}

store_name() {
  case $KHK_STORE in s3) say "r2://(bucket)/$1" ;; *) say "dir://$1" ;; esac
}

s3() {
  aws --endpoint-url "https://$R2_ACCOUNT_ID.r2.cloudflarestorage.com" --region auto \
    s3api "$@" --bucket "$R2_BUCKET" </dev/null
}

s3_missing() { grep -Eq 'NoSuchKey|Not Found|\(404\)' "$STORE_ERR"; }

# store_get KEY FILE: 0 copied, 1 no such key, 2 error.
store_get() {
  case $KHK_STORE in
    s3)
      if s3 get-object --key "$1" "$2" >/dev/null 2>"$STORE_ERR"; then return 0; fi
      if s3_missing; then rm -f "$2"; return 1; fi
      cat "$STORE_ERR" >&2; return 2 ;;
    *)
      [ -f "$STORE_DIR/$1" ] || return 1
      cp "$STORE_DIR/$1" "$2" || return 2 ;;
  esac
}

# store_put_new KEY FILE: write once. 0 written, 3 the key exists, 2 error.
store_put_new() {
  case $KHK_STORE in
    s3)
      if s3 put-object --key "$1" --body "$2" --content-type "$(content_type "$1")" \
        --if-none-match '*' >/dev/null 2>"$STORE_ERR"; then return 0; fi
      if grep -Eq 'PreconditionFailed|\(412\)' "$STORE_ERR"; then return 3; fi
      cat "$STORE_ERR" >&2; return 2 ;;
    *)
      [ ! -e "$STORE_DIR/$1" ] || return 3
      mkdir -p "$(dirname "$STORE_DIR/$1")" && cp "$2" "$STORE_DIR/$1" || return 2 ;;
  esac
}

# store_put KEY FILE: write or replace (channel files only).
store_put() {
  case $KHK_STORE in
    s3)
      s3 put-object --key "$1" --body "$2" --content-type "$(content_type "$1")" \
        --cache-control no-cache >/dev/null ;;
    *) mkdir -p "$(dirname "$STORE_DIR/$1")" && cp "$2" "$STORE_DIR/$1" ;;
  esac
}

# store_list PREFIX: one line per entry directly under PREFIX: "dir NAME" for
# a sub-prefix, "key NAME" for an object. NAME is relative to PREFIX.
store_list() {
  case $KHK_STORE in
    s3)
      s3 list-objects-v2 --prefix "$1" --delimiter / --output json |
        jq -r --arg p "$1" '(.CommonPrefixes[]?.Prefix | "dir " + (ltrimstr($p) | rtrimstr("/"))),
                            (.Contents[]?.Key | "key " + ltrimstr($p))' ;;
    *)
      [ -d "$STORE_DIR/$1" ] || return 0
      for _e in "$STORE_DIR/$1"* "$STORE_DIR/$1".[!.]*; do
        [ -e "$_e" ] || continue
        if [ -d "$_e" ]; then say "dir ${_e##*/}"; else say "key ${_e##*/}"; fi
      done ;;
  esac
}

# store_keys PREFIX: every key under PREFIX, one per line.
store_keys() {
  case $KHK_STORE in
    s3) s3 list-objects-v2 --prefix "$1" --output json | jq -r '.Contents[]?.Key' ;;
    *)
      [ -d "$STORE_DIR/$1" ] || return 0
      (cd "$STORE_DIR" && find "$1" -type f | LC_ALL=C sort) ;;
  esac
}

store_delete() {
  case $KHK_STORE in
    s3) s3 delete-object --key "$1" >/dev/null ;;
    *)
      rm -f -- "$STORE_DIR/$1" || return 1
      rmdir "$(dirname "$STORE_DIR/$1")" 2>/dev/null || true ;; # the version folder, once empty
  esac
}

# put_checked KEY FILE once|replace: upload, then read back and compare.
put_checked() {
  _want=$(sha256_of "$2")
  if dry_run; then
    say "would put $(store_name "$1") ($(size_of "$2") bytes, sha256 $_want)"
    return 0
  fi
  if [ "$3" = once ]; then
    _rc=0; store_put_new "$1" "$2" || _rc=$?
    case $_rc in
      0) ;;
      3) say "exists  $1; comparing" ;;
      *) fail "upload failed: $1" ;;
    esac
  else
    store_put "$1" "$2" || fail "upload failed: $1"
  fi
  _back=$(mktemp)
  store_get "$1" "$_back" || fail "read-back failed: $1"
  _got=$(sha256_of "$_back"); rm -f "$_back"
  [ "$_got" = "$_want" ] || fail "$1 in the bucket differs from this build (sha256 $_got, expected $_want); a published file is never replaced"
  say "put     $(store_name "$1") (sha256 $_want, read back)"
}

# ---- channel -------------------------------------------------------------

# channel_check JSON SIG PUBKEY: the channel file is signed by PUBKEY and the
# trusted comment names the version inside it. Prints "VERSION PREVIOUS"
# (PREVIOUS is "null" when there is none).
channel_check() {
  _tc=$("$MINISIGN" -Q -V -H -p "$3" -x "$2" -m "$1" 2>/dev/null) || { warn "channel signature does not verify"; return 1; }
  _ver=$(jq -r 'select(.schema == 1 and .name == "khk" and .channel == "stable") | .version' "$1") || return 1
  _prev=$(jq -r '.previous // "null"' "$1") || return 1
  is_semver "$_ver" || { warn "channel version is not X.Y.Z: $_ver"; return 1; }
  [ "$_prev" = null ] || is_semver "$_prev" || { warn "channel previous is not X.Y.Z: $_prev"; return 1; }
  [ "$_tc" = "khk channel=stable version=$_ver" ] || { warn "channel trusted comment does not match: $_tc"; return 1; }
  say "$_ver $_prev"
}
