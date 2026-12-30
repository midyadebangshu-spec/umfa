#!/usr/bin/env bash
# Make the key that signs Umfa's phone app, outside the repository, and give it to
# GitHub as two secrets. Run it yourself, once. Run again, it keeps the key there
# is and only hands it to GitHub again.
# Usage: ./apps/umfa-phone/make-key.sh [FOLDER]     (default: ~/umfa-keys)
# A lost key cannot be made again: the app on people's phones could then never be
# updated. Keep a copy of both files off this computer.
set -euo pipefail
dir="${1:-$HOME/umfa-keys}"
repo="$(cd "$(dirname "$0")/../.." && pwd)"
key="$dir/phone-app.p12"
password="$dir/phone-app-password.txt"
die() { echo "$*" >&2; exit 1; }

gh="$(command -v gh || echo "$HOME/.local/bin/gh")"
[[ -x "$gh" ]] || die "GitHub's gh is not installed"
command -v keytool >/dev/null || die "keytool is missing: it comes with Java"
case "$(realpath -m "$dir")/" in "$repo"/*) die "Keep the key outside the repository" ;; esac

umask 077
mkdir -p "$dir"
if [[ ! -e "$key" ]]; then
  [[ -e "$password" ]] || openssl rand -hex 24 | tr -d '\n' >"$password"
  keytool -genkeypair -keystore "$key" -storetype PKCS12 -alias umfa -keyalg RSA \
    -keysize 4096 -validity 10000 -dname "CN=Umfa" -storepass:file "$password"
  echo "Made the key: $key"
fi
[[ -s "$password" ]] || die "The password for $key is missing: $password"
keytool -list -keystore "$key" -storepass:file "$password" -alias umfa >/dev/null ||
  die "That password does not open $key"

cd "$repo"
base64 -w0 "$key" | "$gh" secret set UMFA_PHONE_KEY
"$gh" secret set UMFA_PHONE_KEY_PASSWORD <"$password"
echo
echo "Done. Now copy these two files to a USB stick you keep safe:"
echo "  $key"
echo "  $password"
