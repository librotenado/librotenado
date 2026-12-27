#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# What CHANGELOG.md says about a version, for the release on GitHub: `scripts/release-notes.sh 0.25.0`. Links into the
# repository become links to the files as they were in that version.
set -euo pipefail
cd "$(dirname "$0")/.."
version=${1:?usage: scripts/release-notes.sh <version>}
files="https://github.com/librotenado/librotenado/blob/v$version/"
awk -v version="$version" '
    /^## / { if (inside) exit; inside = ($2 == "[" version "]"); next }
    inside && (written || NF) { print; written = 1 }
    END { exit !written }
' CHANGELOG.md | sed -E "s~\]\((spec|docs|crates)/~](${files}\1/~g"
