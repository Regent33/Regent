#!/usr/bin/env bash
# upload.sh <tag> <file>...: puts the files on the release of that tag. One that
# isn't there yet begins as a draft, which only the owner sees, and publishing it
# is a person's click. Before, the first job to finish published it, and until
# the others were done the install line found a newest release without its archive.
# ponytail: two jobs ending in the same second would make two drafts; delete one.
set -euo pipefail
tag="$1"
shift
gh release view "$tag" > /dev/null 2>&1 ||
  gh release create "$tag" --draft --verify-tag --title "Regent ${tag#v}" --notes ""
gh release upload "$tag" "$@" --clobber
