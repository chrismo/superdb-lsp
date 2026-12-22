#!/usr/bin/env bash
# Prints the version of the given LSP binary if it should be released, or
# nothing if it's a -dev version or its tag exists.
set -euo pipefail

output=$("$1" --version)
version=${output#superdb-lsp }
version=${version%%+*}

if [[ $version == *-* ]]; then
  echo "$version is not a release version" >&2
  exit
fi
if [[ ! $version =~ ^[0-9]+(\.[0-9]+){3}$ ]]; then
  echo "unexpected version: $output" >&2
  exit 1
fi
if [[ -n $(git ls-remote --tags origin "refs/tags/v$version") ]]; then
  echo "v$version is already released" >&2
  exit
fi
echo "$version"
