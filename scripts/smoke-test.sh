#!/usr/bin/env bash
# Starts an image and checks that /health and the page report the expected version.
set -euo pipefail

if [ $# -ne 2 ]; then
  echo "usage: $0 <image> <expected version>" >&2
  exit 2
fi
image=$1
expected=$2

start_timeout=30
container="pointsman-smoke-$$"
work=$(mktemp -d)

cleanup() {
  docker rm --force --volumes "$container" >/dev/null 2>&1 || true
  rm -rf "$work"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

fail() {
  echo "Smoke test failed: $1" >&2
  echo "--- container log ---" >&2
  docker logs "$container" >&2 || true
  exit 1
}

# Follows redirects: without configuration, `/` leads to `/config`.
fetch() {
  curl --silent --show-error --fail --location --noproxy '*' --max-time 3 "$address$1"
}

# Never pulled: the image under test is the local one. Docker picks a free port.
docker run --detach --pull=never --name "$container" --publish 127.0.0.1::8080 "$image" >/dev/null \
  || fail "the container did not start"

deadline=$((SECONDS + start_timeout))
while true; do
  # A stopped container publishes no port.
  published=$(docker port "$container" 8080/tcp 2>/dev/null) || published=""
  address="http://${published%%$'\n'*}"
  if [ -n "$published" ] && fetch /health >"$work/health" 2>"$work/error"; then
    break
  fi
  if [ "$(docker inspect --format '{{.State.Running}}' "$container")" != true ]; then
    fail "the container stopped"
  fi
  if [ "$SECONDS" -ge "$deadline" ]; then
    fail "/health did not answer within $start_timeout s: $(cat "$work/error" 2>/dev/null)"
  fi
  sleep 1
done

status=$(jq -r .status "$work/health") || fail "/health is not JSON"
health_version=$(jq -r .version "$work/health") || fail "/health is not JSON"
[ "$status" = ok ] || fail "/health reports status '$status', expected 'ok'"
[ "$health_version" = "$expected" ] \
  || fail "/health reports version '$health_version', expected '$expected'"

fetch / >"$work/page" || fail "the page did not answer"
page_version=$(sed -n 's/.*Version \([^<]*\)<.*/\1/p' "$work/page")
[ "$page_version" = "$expected" ] \
  || fail "the page shows version '$page_version', expected '$expected'"

echo "Smoke test passed: $image reports version $expected"
