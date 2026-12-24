#!/bin/bash
# Build and test the application from native/ alone, without Node.js:
#   check-alone.sh [commit] [cargo arguments...]
# The files come from a commit (default HEAD) and go to a new folder, so that
# nothing outside native/ can be read by accident. CARGO_TARGET_DIR is used if set.
set -euo pipefail
root="$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
commit="${1:-HEAD}"
(( $# )) && shift
(( $# )) || set -- build --release
copy="$(mktemp -d)"
trap 'rm -rf "$copy"' EXIT
git -C "$root" archive "$commit" native LICENSE | tar -x -C "$copy"
if find "$copy" -type l | grep -q .; then
    echo "error: links lead out of native/" >&2
    exit 1
fi
# A node which stops the build instead of the real one.
mkdir "$copy/bin"
printf '#!/bin/sh\necho "node was called: $*" >&2\nexit 97\n' > "$copy/bin/node"
chmod +x "$copy/bin/node"
cd "$copy/native/metal"
PATH="$copy/bin:$PATH" cargo "$@" --locked
