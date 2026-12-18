#!/bin/sh
set -eu

case "${RUN_MIGRATIONS:-0}" in
  1) app migrate --force --no-interaction ;;
  0) ;;
  *) echo "RUN_MIGRATIONS must be 0 or 1" >&2; exit 1 ;;
esac
case "${RUN_SEEDERS:-0}" in
  1) app db:seed --force --no-interaction ;;
  0) ;;
  *) echo "RUN_SEEDERS must be 0 or 1" >&2; exit 1 ;;
esac
exec app "$@"
