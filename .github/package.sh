#!/usr/bin/env bash
# Puts the version's .zip, its SHA-256 and the CHANGELOG notes in `dist/`.
set -euo pipefail

version=$(sed -n 's/^version = "\(.*\)".*/\1/p' Cargo.toml | head -n 1)
zip="penumbra-$version.zip"

rm -rf dist
mkdir -p dist/files
cp target/release/penumbra.exe LICENSE dist/files/
(cd dist/files && 7z a "../$zip" ./* > /dev/null)
(cd dist && sha256sum "$zip" > "$zip.sha256")
rm -r dist/files

awk -v version="$version" '
  /^## / { found = ($2 == version); next }
  found
' CHANGELOG.md > dist/notes.md
if ! grep -q '[^[:space:]]' dist/notes.md; then
  echo "CHANGELOG.md has no notes for version $version" >&2
  exit 1
fi
echo "$version" > dist/version
