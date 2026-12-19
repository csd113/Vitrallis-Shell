#!/bin/sh
# Start from the active local text console, as the installed user.
set -eu
: "${HOME:?Expected the normal device user home}"
exec "$HOME/.local/share/vitrallis/launch" "$@"
