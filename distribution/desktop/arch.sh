#!/usr/bin/env bash
set -euo pipefail
version=$(python3 -c 'import tomllib; print(tomllib.load(open("Cargo.toml","rb"))["workspace"]["package"]["version"])')
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
mkdir -p arch-dist
input=$(mktemp -d)
sed "s/^pkgver=.*/pkgver=$version/" distribution/desktop/PKGBUILD > "$input/PKGBUILD"
cp target/release/WhiteLauncher distribution/desktop/whitelauncher.desktop LICENSE NOTICE.txt ATTRIBUTION.md "$input/"
cp packages/oneclient_app/icons/512x512.png "$input/whitelauncher.png"
cat > "$input/window.sh" <<'EOF'
set -eu
cd "$HOME"
whitelauncher &
pid=$!
trap 'kill "$pid" || true' EXIT
timeout 60 xdotool search --sync --onlyvisible --pid "$pid" getwindowname
EOF
docker run --rm -v "$input:/input:ro" -v "$PWD/arch-dist:/out" archlinux:base-devel bash -ec '
    useradd -m builder
    cp /input/* /home/builder/
    cd /home/builder
    runuser -u builder -- makepkg --nodeps --noconfirm
    cp *.pkg.tar.zst /out/'
docker run --rm -v "$PWD/arch-dist:/out:ro" -v "$input:/input:ro" archlinux:base bash -ec '
    pacman -Syu --noconfirm --needed
    pacman -U --noconfirm /out/*.pkg.tar.zst
    pacman -Qk whitelauncher
    test "$(stat -c %u:%g /usr/bin/whitelauncher)" = 0:0
    ldd /usr/bin/whitelauncher > /tmp/libs
    cat /tmp/libs
    if grep "not found" /tmp/libs; then exit 1; fi
    test "$(sha256sum < /input/WhiteLauncher)" = "$(sha256sum < /usr/bin/whitelauncher)"
    pacman -S --noconfirm --needed xorg-server-xvfb xorg-xauth xdotool mesa ttf-dejavu
    useradd -m tester
    install -m644 /input/window.sh /tmp/window.sh
    runuser -u tester -- env LIBGL_ALWAYS_SOFTWARE=1 xvfb-run -a bash /tmp/window.sh'
cd arch-dist
sha256sum ./*.pkg.tar.zst > SHA256SUMS
sha256sum -c SHA256SUMS
