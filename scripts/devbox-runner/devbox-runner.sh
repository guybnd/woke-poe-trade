#!/bin/bash
# GitHub Actions runners for the Tests workflow and the native app's check on the devbox (Linux). Each runs
# in its own container: see Dockerfile, and "Runners on the devbox" in DEVELOPING.md.
#
#   devbox-runner.sh build      build the image and check the guard in it
#   devbox-runner.sh install    build, register the runners and start them;
#                               they start with the machine from then on
#   devbox-runner.sh update     build again and put the runners on the new image
#   devbox-runner.sh start      start them again
#   devbox-runner.sh stop       stop sending runs here, let running jobs finish
#                               (up to 90 minutes), stop
#   devbox-runner.sh use MODE   who gets the runs (repo variable WOKE_DEVBOX):
#                               off     GitHub's machines
#                               spill   shared: no e2e or performance jobs here,
#                                       and nothing more while a run's tests are
#                               always  the devbox only, runs wait for each other
#   devbox-runner.sh status     what is running, and what the guard refused
#   devbox-runner.sh net-test   check that the runners can't reach the home network
#   devbox-runner.sh uninstall  stop, unregister and delete them
#
# Needs docker (through sudo) and gh signed in as the repo's owner.
set -euo pipefail
cd "$(dirname "$0")"
SLUG=guybnd/woke-poe-trade
IMAGE=woke-runner
# name, label, CPUs, memory. The big ones take the tests; the small one takes
# the jobs that only decide or add up, so those never wait behind tests. The
# machine is shared with other projects' CI and work: a test job waits for room
# in its slot pool (job-started.sh), so when the machine is idle these can use
# all of it. The caps are only there so a runaway job dies, not the machine.
RUNNERS=(
  "woke-devbox-1 woke-devbox 0-15 10g"
  "woke-devbox-2 woke-devbox 0-15 10g"
  "woke-devbox-small woke-devbox-small 0-15 1g"
)
# All of them together, whatever each is allowed.
SLICE=wokerunner.slice
SLICE_MAX=16G
# The machine's slot pool (see job-started.sh): its program and settings, and
# what the machine writes for it, read-only; its state, which holds nothing but
# who waits and who runs, writable. The machine never follows a link in there.
POOL="-v /opt/slotpool:/opt/slotpool:ro -v /run/slotpool:/run/slotpool -v /run/slotpool-host:/run/slotpool-host:ro"
# Their own docker network, apart from the machine's other containers.
NET=woke-runner

say () { echo "devbox-runner: $*"; }

build () {
  local rel v sha pw
  rel=$(gh api repos/actions/runner/releases/latest)
  v=$(jq -r '.tag_name | ltrimstr("v")' <<< "$rel")
  sha=$(jq -r .body <<< "$rel" | grep -oP '(?<=<!-- BEGIN SHA linux-x64 -->)[0-9a-f]{64}')
  pw=$(jq -r '.packages["node_modules/@playwright/test"].version' ../../testing/package-lock.json)
  say "runner $v, Playwright $pw"
  sudo docker build -t $IMAGE --build-arg RUNNER_VERSION="$v" --build-arg RUNNER_SHA256="$sha" --build-arg PLAYWRIGHT_VERSION="$pw" .
  sudo docker run --rm -i --network none --user runner --entrypoint /opt/woke-guard/bin/bash $IMAGE -s < guard-test.sh
}

network () { sudo docker network inspect $NET > /dev/null 2>&1 || sudo docker network create $NET > /dev/null; }

# A runner that fails the check is stopped, so nothing runs on it.
checked () {
  sleep 5
  net_test "$1" && return
  sudo docker stop "$1" > /dev/null
  say "$1 failed the network check and is stopped. Once that's fixed: devbox-runner.sh update, then devbox-runner.sh use $2"
  exit 1
}

# The router, this machine on the home network, and this machine as docker's gateway.
net_test () {
  local router lan
  router=$(ip -4 route show default | awk '{ print $3; exit }')
  lan=$(ip -4 route get "$router" | grep -oP 'src \K\S+')
  sudo docker exec -i --user runner "$1" /opt/woke-guard/bin/bash -s "$router:80" "$router:443" "$router:53" "$lan:22" \
    "$(sudo docker network inspect $NET -f '{{(index .IPAM.Config 0).Gateway}}'):22" < net-test.sh
}

slice () {
  printf '[Slice]\nMemoryMax=%s\nMemorySwapMax=0\nCPUWeight=100\nIOWeight=50\n' $SLICE_MAX | sudo tee /etc/systemd/system/$SLICE > /dev/null
  sudo systemctl daemon-reload
}

# What net.sh needs to set the rules, change user and drop all this; the runner
# itself ends up with none of it, and no way to gain any.
CAPS="--cap-drop ALL --cap-add NET_ADMIN --cap-add SETUID --cap-add SETGID --cap-add SETPCAP --cap-add KILL --security-opt no-new-privileges"

# No docker socket and none of the host's folders but the slot pool's. The memory
# cap has no swap on top: a job over it dies, not the machine.
up () {
  local name=$1 label=$2 cpus=$3 mem=$4
  network
  sudo docker run -d --init --network $NET --name "$name" --hostname "$name" --restart unless-stopped \
    --cgroup-parent $SLICE --cpuset-cpus "$cpus" --cpu-shares 128 --memory "$mem" --memory-swap "$mem" --pids-limit 4096 --oom-score-adj 500 \
    $CAPS --shm-size 1g \
    --stop-signal INT --stop-timeout 60 $POOL -v "$name:/runner" $IMAGE > /dev/null
  say "$name up ($label, CPUs $cpus, $mem)"
}

install () {
  build
  slice
  network
  local r name label cpus mem
  for r in "${RUNNERS[@]}"; do
    read -r name label cpus mem <<< "$r"
    if has "$name"; then say "$name is already here"; continue; fi
    gh api -X POST "repos/$SLUG/actions/runners/registration-token" --jq .token |
      sudo docker run --rm -i --init --network $NET $CAPS -v "$name:/runner" $IMAGE register $SLUG "$name" "$label"
    up "$name" "$label" "$cpus" "$mem"
    checked "$name" spill
  done
  heartbeat
}

# Every 2 minutes, while a runner for tests is up: "the devbox is here", as the repo variable
# WOKE_DEVBOX_SEEN (Unix seconds). native-check.yml sends nothing here once that is old, so a devbox that is
# off holds nothing up. It runs outside the containers, as whoever runs this, with their gh.
heartbeat () {
  sudo tee /usr/local/bin/woke-devbox-seen > /dev/null <<BEAT
#!/bin/bash
n=\$(gh api "repos/$SLUG/actions/runners?per_page=100" --jq '[.runners[] | select(.status == "online" and any(.labels[]; .name == "woke-devbox"))] | length') || exit 1
[ "\$n" = 0 ] || gh variable set WOKE_DEVBOX_SEEN -R $SLUG --body "\$(date +%s)"
BEAT
  sudo chmod 0755 /usr/local/bin/woke-devbox-seen
  printf '[Unit]\nDescription=Tells GitHub that the Woke runners are up\n[Service]\nType=oneshot\nUser=%s\nEnvironment="PATH=%s"\nTimeoutStartSec=60\nExecStart=/usr/local/bin/woke-devbox-seen\n' \
    "$(id -un)" "$PATH" | sudo tee /etc/systemd/system/woke-devbox-seen.service > /dev/null
  printf '[Unit]\nDescription=Tells GitHub that the Woke runners are up\n[Timer]\nOnBootSec=1min\nOnUnitActiveSec=2min\nAccuracySec=5s\n[Install]\nWantedBy=timers.target\n' |
    sudo tee /etc/systemd/system/woke-devbox-seen.timer > /dev/null
  sudo systemctl daemon-reload
  if sudo systemctl start woke-devbox-seen.service; then
    sudo systemctl enable --now woke-devbox-seen.timer > /dev/null 2>&1
    say 'the heartbeat is on'
  else say 'no heartbeat (journalctl -u woke-devbox-seen says why): the native check stays on GitHub'; fi
}

mode () { local m; m=$(gh api "repos/$SLUG/actions/variables/WOKE_DEVBOX" --jq .value 2>/dev/null) || m=off; echo "$m"; }
has () { sudo docker ps -a --format '{{.Names}}' | grep -qx "$1"; }

# Runs that started before now and may still send a job here: a run keeps the
# runners it was given at its start, and its last job comes minutes after the rest.
unfinished () {
  for s in queued in_progress; do
    gh api "repos/$SLUG/actions/workflows/test.yml/runs?status=$s&per_page=100" --jq ".workflow_runs[] | select(.created_at <= \"$1\") | .id"
    # GitHub knows this one only once it has run.
    gh api "repos/$SLUG/actions/workflows/native-check.yml/runs?status=$s&per_page=100" --jq ".workflow_runs[] | select(.created_at <= \"$1\") | .id" 2> /dev/null || true
  done
}

update () {
  build
  slice
  local mode r name label cpus mem
  mode=$(mode)
  stop
  for r in "${RUNNERS[@]}"; do
    read -r name label cpus mem <<< "$r"
    if has "$name"; then sudo docker rm "$name" > /dev/null; up "$name" "$label" "$cpus" "$mem"; checked "$name" "$mode"; fi
  done
  # Runners added to RUNNERS since the install.
  for r in "${RUNNERS[@]}"; do
    read -r name label cpus mem <<< "$r"
    has "$name" && continue
    gh api -X POST "repos/$SLUG/actions/runners/registration-token" --jq .token |
      sudo docker run --rm -i --init --network $NET $CAPS -v "$name:/runner" $IMAGE register $SLUG "$name" "$label"
    up "$name" "$label" "$cpus" "$mem"
    checked "$name" "$mode"
  done
  gh variable set WOKE_DEVBOX -R $SLUG --body "$mode"
  heartbeat
}

stop () {
  gh variable set WOKE_DEVBOX -R $SLUG --body off
  say 'new runs go to GitHub'
  local now left
  now=$(date -u +%FT%TZ)
  for _ in $(seq 180); do
    left=$(unfinished "$now" | wc -l)
    [ "$left" = 0 ] && break
    say "waiting for $left runs"; sleep 30
  done
  for r in "${RUNNERS[@]}"; do if has "${r%% *}"; then sudo docker stop "${r%% *}" > /dev/null; fi; done
}

case "${1:-status}" in
  build) build ;;
  install) install ;;
  update) update ;;
  net-test) for r in "${RUNNERS[@]}"; do net_test "${r%% *}"; done ;;
  start) for r in "${RUNNERS[@]}"; do sudo docker start "${r%% *}"; done; say "now: devbox-runner.sh use spill (or always)" ;;
  stop) stop ;;
  use)
    case "${2:-}" in off|spill|always) gh variable set WOKE_DEVBOX -R $SLUG --body "$2" ;; *) say 'use off, spill or always'; exit 1 ;; esac ;;
  status)
    say "runs go to: $(mode)"
    gh api "repos/$SLUG/actions/runners" --jq '.runners[] | "  \(.name): \(.status)\(if .busy then ", busy" else "" end)"'
    for r in "${RUNNERS[@]}"; do sudo docker exec --user runner "${r%% *}" sh -c 'tail -n 5 /runner/guard.log 2>/dev/null' || true; done ;;
  uninstall)
    stop
    for r in "${RUNNERS[@]}"; do
      name=${r%% *}
      if has "$name"; then sudo docker rm "$name" > /dev/null; fi
      gh api "repos/$SLUG/actions/runners" --jq ".runners[] | select(.name == \"$name\") | .id" | xargs -r -I{} gh api -X DELETE "repos/$SLUG/actions/runners/{}"
      sudo docker volume rm -f "$name" > /dev/null
    done
    sudo docker network rm $NET > /dev/null 2>&1 || true
    sudo systemctl disable --now woke-devbox-seen.timer > /dev/null 2>&1 || true
    sudo rm -f /etc/systemd/system/woke-devbox-seen.{service,timer} /usr/local/bin/woke-devbox-seen
    gh variable delete WOKE_DEVBOX_SEEN -R $SLUG > /dev/null 2>&1 || true
    sudo rm -f /etc/systemd/system/$SLICE; sudo systemctl daemon-reload ;;
  *) sed -n '2,25p' "$0"; exit 1 ;;
esac
