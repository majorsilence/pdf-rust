#!/usr/bin/env bash
# Download the Linux x64 pdfnative library from a majorsilence/Reporting release
# and export the env var the wrapper tests and examples need.
#
#   usage: fetch-pdfnative.sh stable|prerelease|<tag>
#
# Requires: gh (with GH_TOKEN), unzip.  Appends PDFNATIVE_LIB and PDFNATIVE_TAG
# to $GITHUB_ENV when it is set.
set -euo pipefail

repo=majorsilence/Reporting
channel="${1:?usage: fetch-pdfnative.sh stable|prerelease|<tag>}"
dest="${RUNNER_TEMP:-/tmp}/pdfnative"

case "$channel" in
  stable)     tag=$(gh release view --repo "$repo" --json tagName -q .tagName) ;;
  prerelease) tag=$(gh release list --repo "$repo" --limit 30 --json tagName,isPrerelease \
                      -q '[.[] | select(.isPrerelease)][0].tagName') ;;
  *)          tag="$channel" ;;
esac
[ -n "$tag" ] && [ "$tag" != null ] || { echo "could not resolve a '$channel' release" >&2; exit 1; }
echo "Using $repo release $tag"

rm -rf "$dest" && mkdir -p "$dest"
gh release download "$tag" --repo "$repo" -D "$dest" -p '*-majorsilence-pdfnative-linux-x64.zip'
unzip -q "$dest"/*.zip -d "$dest/native"
lib=$(find "$dest/native" -name pdfnative.so | head -n 1)
[ -f "$lib" ] || { echo "pdfnative.so not found in release $tag" >&2; exit 1; }

echo "PDFNATIVE_LIB=$lib  PDFNATIVE_TAG=$tag"
if [ -n "${GITHUB_ENV:-}" ]; then
  {
    echo "PDFNATIVE_LIB=$lib"
    echo "PDFNATIVE_TAG=$tag"
    echo "DOTNET_SYSTEM_GLOBALIZATION_INVARIANT=1"
  } >> "$GITHUB_ENV"
fi
