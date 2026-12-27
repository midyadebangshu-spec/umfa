#!/usr/bin/env bash
# Make the keys for Umfa's updates. Run this ONCE, on your own computer.
# Usage: ./scripts/make-keys.sh FOLDER
# FOLDER is for the secret halves, outside the project. The public halves go to
# packaging/keys/, to be committed. docs/UPDATES.md says what to do with each.
set -euo pipefail
repo="$(cd "$(dirname "$0")/.." && pwd)"
folder="${1:?a folder for the secret keys, outside the project}"
keyring="${UMFA_KEYRING:-$repo/packaging/keys/umfa-archive-keyring.gpg}"

# Installed computers trust the keys they were given: new ones would lock them out
[[ ! -e "$keyring" ]] || { echo "Keys exist already ($keyring). Nothing was changed." >&2; exit 1; }
# Looked at before anything is made
folder="$(realpath -m "$folder")"
case "$folder/" in "$repo"/*) echo "Keep the secret keys outside the project." >&2; exit 1 ;; esac
mkdir -p "$folder"
for f in signing-key.asc spare-key.asc deploy-key; do
  [[ ! -e "$folder/$f" ]] || { echo "$folder/$f exists already. Nothing was changed." >&2; exit 1; }
done
umask 077

home="$(mktemp -d)"
trap 'gpgconf --homedir "$home" --kill all 2>/dev/null; rm -rf "$home"' EXIT
export GNUPGHOME="$home"
key_of() { gpg --list-secret-keys --with-colons "$1" | awk -F: '$1 == "fpr" { print $10; exit }'; }

# The one that signs, held by GitHub: no password, a workflow could not type one
gpg --batch --quiet --passphrase '' --quick-gen-key 'Umfa updates <updates@umfa.invalid>' ed25519 sign never
# The spare, for the day the first is lost or seen by someone: with a password
echo "Now the spare key. Choose a password for it, and remember it."
spare=()
if [[ -n "${UMFA_SPARE_PASSWORD:-}" ]]; then spare=(--batch --pinentry-mode loopback --passphrase "$UMFA_SPARE_PASSWORD"); fi
gpg --quiet "${spare[@]}" --quick-gen-key 'Umfa updates spare <spare@umfa.invalid>' ed25519 sign never

gpg --batch --armor --export-secret-keys "$(key_of updates@umfa.invalid)" > "$folder/signing-key.asc"
gpg "${spare[@]}" --armor --export-secret-keys "$(key_of spare@umfa.invalid)" > "$folder/spare-key.asc"
[[ -s "$folder/signing-key.asc" && -s "$folder/spare-key.asc" ]] || { echo "The keys could not be saved." >&2; exit 1; }
# Lets the publishing workflow write to the public repository, and nothing else
ssh-keygen -q -t ed25519 -N '' -C 'umfa publishing' -f "$folder/deploy-key"

mkdir -p "$(dirname "$keyring")"
gpg --batch --export > "$keyring"
chmod 0644 "$keyring"

cat <<DONE

Public keys: $keyring   (commit this)
Secret, in $folder:
  signing-key.asc   GitHub secret UMFA_SIGNING_KEY, and a copy kept offline
  spare-key.asc     offline only: move it off this computer
  deploy-key        GitHub secret UMFA_PACKAGES_KEY
  deploy-key.pub    public repository, Settings, Deploy keys, with write access
DONE
