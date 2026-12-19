#!/usr/bin/env bash
# Forwarded SELFTEST leg (material-expansion slice): resolve the
# launcher-built export on whichever box runs this, then run the
# fail-capable harness with SELFTEST=1. Kept separate from e2e.sh so
# the forwarded invocation needs no nested quoting through the slot
# runner's ssh layer.
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/../../.." && pwd)
cd "$root"
# REMOVED launcher-game local path (GH-only 2026-12-15): hosted workflow sets env/builds — see gh-slice.sh
cd ports/silentgear
SELFTEST=1 exec bash tools/e2e.sh
