#!/bin/sh
# Starts the runner in /runner (a volume, so its registration, installs and
# builds are kept). The first start registers it with the one-time token that
# devbox-runner.sh passes on stdin.
set -e
cd /runner
# Settings a job may have left: they would override the image's, the guard's too.
rm -f .env .path
# A job's leftovers in /tmp go with each start.
find /tmp -mindepth 1 -delete 2>/dev/null || true
[ -x ./run.sh ] || cp -a /opt/runner-dist/. .
if [ "$1" = register ]; then
  # Registered by an install that failed later on: keep it.
  [ ! -f .runner ] || exit 0
  read -r token
  exec ./config.sh --unattended --url "https://github.com/$2" --token "$token" \
    --name "$3" --labels "$4" --work _work --replace
fi
exec ./run.sh
