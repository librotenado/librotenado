#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# Whether the checkout can be released as a version: `scripts/release-check.sh 0.25.0`. Says everything that is wrong,
# changes nothing. The release workflow runs it before anybody is asked to approve.
set -euo pipefail
cd "$(dirname "$0")/.."
version=${1:-}
if ! [[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$ ]]; then
    echo "usage: scripts/release-check.sh <version>, e.g. 0.25.0" >&2
    exit 2
fi

wrong=0
problem() { # file, what is wrong
    wrong=1
    echo "$1: $2" >&2
    if [ -n "${GITHUB_ACTIONS:-}" ]; then echo "::error file=$1::$2"; fi
}

said=$(sed -n '/^\[workspace\.package\]/,/^\[/s/^version = "\(.*\)"/\1/p' Cargo.toml)
[ "$said" = "$version" ] || problem Cargo.toml "says version ${said:-(none)}, not $version"
said=$(grep -A 1 '^name = "librotenado"$' Cargo.lock | sed -n 's/^version = "\(.*\)"/\1/p')
[ "$said" = "$version" ] || problem Cargo.lock "says version ${said:-(none)}, not $version"

# The newest section is the version's, with the day of the release.
heading=$(grep '^## ' CHANGELOG.md | grep -v -m 1 '^## \[Unreleased\]' || true)
[[ "$heading " == "## [$version] "* ]] || problem CHANGELOG.md "the newest section is \"$heading\", not [$version]"
[[ $heading =~ \ –\ [0-9]{4}-[0-9]{2}-[0-9]{2}$ ]] || problem CHANGELOG.md "\"$heading\" has no date"
scripts/release-notes.sh "$version" >/dev/null || problem CHANGELOG.md "nothing is written about $version"

[ "$wrong" = 0 ] || exit 1
echo "$version can be released"
