#!/usr/bin/env bash
# Scans an image for secrets: every layer, the image settings and the program's text.
set -euo pipefail

if [ $# -ne 1 ]; then
  echo "usage: $0 <image>" >&2
  exit 2
fi
image=$1

for tool in docker gitleaks jq strings tar; do
  command -v "$tool" >/dev/null || { echo "$0 needs $tool" >&2; exit 2; }
done

work=$(mktemp -d)
cleanup() {
  # Layers hold folders without write permission.
  chmod -R u+rwX "$work"
  rm -rf "$work"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

mkdir "$work/archive" "$work/scan"
docker save "$image" | tar -x -C "$work/archive"
manifest="$work/archive/manifest.json"

# Layers stay apart, so that a file deleted by a later layer is still scanned:
# gitleaks does not open the layers of a saved image by itself.
number=0
while IFS= read -r layer; do
  number=$((number + 1))
  folder="$work/scan/layer-$number"
  mkdir "$folder"
  tar -x --no-same-owner -C "$folder" -f "$work/archive/$layer"
  chmod -R u+rwX "$folder"
done < <(jq -r '.[0].Layers[]' "$manifest")

# Environment, labels and the commands of the build history.
jq . "$work/archive/$(jq -r '.[0].Config' "$manifest")" >"$work/scan/image-settings.json"

cd "$work/scan"
shopt -s nullglob
programs=(layer-*/usr/local/bin/pointsman)
if [ ${#programs[@]} -eq 0 ]; then
  echo "Image scan failed: no layer of $image holds /usr/local/bin/pointsman" >&2
  exit 1
fi

found=0
scan() {
  gitleaks "$@" --redact --verbose --no-banner --ignore-gitleaks-allow || found=1
}

echo "Scanning $number layers and the image settings"
scan dir .

# gitleaks skips binary files, archives and some file types without saying so: scan here the
# text of any such file the Dockerfile adds. Not of every file: the text of Debian's OpenSSL
# library holds a false alert.
for program in "${programs[@]}"; do
  echo "Scanning the text of $program"
  strings --all "$program" >"$work/text"
  scan stdin <"$work/text"
done

if [ "$found" -ne 0 ]; then
  echo "Image scan failed: secret found in $image, or gitleaks error; see above" >&2
  exit 1
fi
echo "Image scan passed: no secret found in $image"
