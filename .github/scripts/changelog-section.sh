#!/usr/bin/env bash
# Print the curated CHANGELOG.md section for one version, so release notes are
# the text a human wrote instead of something generated from commit subjects.
#
#   changelog-section.sh <changelog> <version>
#
# The section is the "## [<version>]" heading (the file uses
# "## [2.1.0] - YYYY-MM-DD") and everything up to the next "## [" heading or the
# end of the file, with trailing blank lines removed. Exits 2 with an error
# annotation when the file or the section is missing, so a release cannot ship
# an empty body.
set -euo pipefail

usage="usage: changelog-section.sh <changelog> <version>"
file="${1:?$usage}"
version="${2:?$usage}"

if [ ! -f "$file" ]; then
  echo "::error::no changelog at ${file}" >&2
  exit 2
fi

rc=0
awk -v version="$version" '
  function section_title(line) {
    title = line
    sub(/^## \[/, "", title)
    sub(/\].*$/, "", title)
    return title
  }

  /^## \[/ {
    if (inside) exit
    if (section_title($0) == version) inside = 1
  }

  inside {
    count++
    lines[count] = $0
  }

  END {
    if (!inside) exit 2
    last = count
    while (last > 0 && lines[last] ~ /^[[:space:]]*$/) last--
    for (i = 1; i <= last; i++) print lines[i]
  }
' "$file" || rc=$?

if [ "$rc" -eq 2 ]; then
  echo "::error::${file} has no '## [${version}]' section; add it before releasing ${version}" >&2
  exit 1
elif [ "$rc" -ne 0 ]; then
  echo "::error::could not read ${file} for version ${version} (awk exit ${rc})" >&2
  exit "$rc"
fi
