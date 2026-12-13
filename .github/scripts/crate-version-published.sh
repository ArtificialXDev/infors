#!/usr/bin/env bash
# Report whether a crate version exists on crates.io.
#
# Reads the registry's own version list instead of the cargo index (which lags
# behind a publish by minutes), so a retry right after an accepted upload sees
# the truth. A yanked version counts as published: cargo refuses to upload over
# it, so the caller must skip rather than try.
#
# usage: crate-version-published.sh <crate> <version>
#
# exit 0 -> <version> is on crates.io
# exit 1 -> <version> is not on crates.io
# exit 2 -> could not determine (network/API failure); the caller must not treat
#           this as "not published" and blindly upload.
set -euo pipefail

crate="${1:?usage: crate-version-published.sh <crate> <version>}"
version="${2:?usage: crate-version-published.sh <crate> <version>}"

api="https://crates.io/api/v1/crates/${crate}/versions"
user_agent="infors-release-workflow (https://github.com/${GITHUB_REPOSITORY:-Unanimous-Inc/infors})"

body=$(mktemp)
trap 'rm -f "$body"' EXIT

http_status=""
for attempt in 1 2 3; do
  if http_status=$(curl -sS --retry 2 --retry-delay 2 --connect-timeout 20 --max-time 60 \
      -o "$body" -w '%{http_code}' \
      -H "User-Agent: ${user_agent}" -H 'Accept: application/json' \
      "${api}"); then
    case "$http_status" in
      200) break ;;
      404)
        echo "${crate} does not exist on crates.io yet"
        exit 1
        ;;
      *)
        echo "crates.io API returned HTTP ${http_status} (attempt ${attempt}/3)" >&2
        ;;
    esac
  else
    echo "crates.io API request failed (attempt ${attempt}/3)" >&2
  fi
  sleep 5
done

if [ "$http_status" != "200" ]; then
  echo "::error::could not read ${api} after 3 attempts (last HTTP status: ${http_status:-none})"
  exit 2
fi

if ! jq -e 'has("versions") and (.versions | type == "array")' "$body" >/dev/null; then
  echo "::error::crates.io API returned an unexpected payload" >&2
  head -c 500 "$body" >&2 || true
  echo >&2
  exit 2
fi

if jq -e --arg v "$version" 'any(.versions[]; .num == $v)' "$body" >/dev/null; then
  echo "${crate} ${version} is published on crates.io"
  exit 0
fi

echo "${crate} ${version} is not published on crates.io"
exit 1
