#!/usr/bin/env bash
# Monta em `dist/` o .zip da versão, o SHA-256 e as notas do CHANGELOG.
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
  echo "O CHANGELOG.md não tem notas para a versão $version" >&2
  exit 1
fi
echo "$version" > dist/version
