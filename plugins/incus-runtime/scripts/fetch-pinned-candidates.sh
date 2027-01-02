#!/bin/bash
# Fetch and verify the pinned primary packages only. This is source acquisition,
# not a host installer or a complete runtime builder.
set -euo pipefail
[[ $# == 1 ]] || { echo "usage: $0 existing-empty-output-directory" >&2; exit 2; }
out="$(cd "$1" && pwd)"
[[ -z "$(ls -A "$out")" ]] || { echo "Output directory must be empty" >&2; exit 1; }
root="$(cd "$(dirname "$0")/.." && pwd)"
lock="$root/runtime-inputs.lock.json"
evidence="$root/provenance/zabbly-trixie-20270101"
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT
export GNUPGHOME="$tmp/gpg"
mkdir -m700 "$GNUPGHOME"
fingerprint="$(jq -er '.signed_index.fingerprint' "$lock")"
gpg --batch --show-keys --with-colons "$evidence/key.asc" | awk -F: '$1=="fpr"{print $10;exit}' | grep -Fx "$fingerprint" >/dev/null
gpg --batch --dearmor -o "$tmp/trusted.gpg" "$evidence/key.asc"
gpgv --keyring "$tmp/trusted.gpg" "$evidence/InRelease"
printf '%s  %s\n' "$(jq -er '.signed_index.inrelease_sha256' "$lock")" "$evidence/InRelease" | sha256sum -c -
printf '%s  %s\n' "$(jq -er '.signed_index.packages_sha256' "$lock")" "$evidence/Packages.gz" | sha256sum -c -
signed_index_hash="$(awk '/^SHA256:/{on=1;next} on && $3=="main/binary-amd64/Packages.gz"{print $1;exit}' "$evidence/InRelease")"
[[ "$signed_index_hash" == "$(jq -er '.signed_index.packages_sha256' "$lock")" ]]
gzip -dc "$evidence/Packages.gz" >"$tmp/index"
jq -c '.packages[]' "$lock" | while IFS= read -r record; do
  path="$(jq -er '.path' <<<"$record")"
  name="$(jq -er '.name' <<<"$record")"
  version="$(jq -er '.version' <<<"$record")"
  digest="$(jq -er '.sha256' <<<"$record")"
  size="$(jq -er '.size' <<<"$record")"
  awk -v name="$name" -v version="$version" -v path="$path" -v sha="$digest" -v size="$size" '
    BEGIN{RS="";FS="\n";found=0}
    {p=v=f=h=s=a=0;for(i=1;i<=NF;i++){p+=($i=="Package: "name);v+=($i=="Version: "version);
      f+=($i=="Filename: "path);h+=($i=="SHA256: "sha);s+=($i=="Size: "size);a+=($i=="Architecture: amd64")}
      if(p&&v&&f&&h&&s&&a)found++}
    END{exit found!=1}
  ' "$tmp/index"
  [[ "$path" =~ ^pool/main/i/incus/incus-(base|client)_[0-9.]+-debian13-[0-9]+_amd64\.deb$ && "$digest" =~ ^[a-f0-9]{64}$ ]]
  curl --fail --silent --show-error --location --max-time 180 "$(jq -er '.upstream' "$lock")/$path" -o "$out/${path##*/}.partial"
  printf '%s  %s\n' "$digest" "$out/${path##*/}.partial" | sha256sum -c -
  mv "$out/${path##*/}.partial" "$out/${path##*/}"
done
echo "Primary packages verified. Dependency closure remains incomplete; no installable runtime was built."
