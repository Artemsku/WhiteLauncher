#!/usr/bin/env bash
set -euo pipefail
version=$(python3 -c 'import tomllib; print(tomllib.load(open("Cargo.toml","rb"))["workspace"]["package"]["version"])')
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
exe="$PWD/target/release/WhiteLauncher"
icon="$PWD/packages/oneclient_app/icons/512x512.png"
out="$PWD/dist"
work=$(mktemp -d)
mkdir -p "$out"
if [[ $(uname -s) == Darwin ]]; then
    arch=$(uname -m)
    app="$work/image/WhiteLauncher.app"
    contents="$app/Contents"
    mkdir -p "$contents/MacOS" "$contents/Resources" "$work/W.iconset"
    install -m755 "$exe" "$contents/MacOS/WhiteLauncher"
    cp LICENSE ATTRIBUTION.md NOTICE.txt "$contents/Resources/"
    for n in 16 32 128 256 512; do
        sips -z "$n" "$n" "$icon" --out "$work/W.iconset/icon_${n}x$n.png" >/dev/null
        double=$((n*2))
        sips -z "$double" "$double" "$icon" --out "$work/W.iconset/icon_${n}x$n@2x.png" >/dev/null
    done
    iconutil -c icns "$work/W.iconset" -o "$contents/Resources/WhiteLauncher.icns"
    python3 - "$contents/Info.plist" "$version" <<'PY'
import plistlib,sys
with open(sys.argv[1],"wb") as file:
    plistlib.dump(dict(CFBundleName="WhiteLauncher", CFBundleDisplayName="WhiteLauncher",
        CFBundleExecutable="WhiteLauncher", CFBundleIconFile="WhiteLauncher.icns",
        CFBundleIdentifier="com.whitelauncher.WhiteLauncher", CFBundlePackageType="APPL",
        CFBundleVersion=sys.argv[2], CFBundleShortVersionString=sys.argv[2],
        LSMinimumSystemVersion="13.0", NSHighResolutionCapable=True),file)
PY
    plutil -lint "$contents/Info.plist"
    lipo "$contents/MacOS/WhiteLauncher" -verify_arch "$arch"
    otool -L "$exe"
    if otool -L "$exe" | grep -E '^[[:space:]]*(/opt/|/usr/local/|@rpath/)' ; then exit 1; fi
    codesign --force --sign - "$app"
    codesign --verify --strict --verbose "$app"
    ln -s /Applications "$work/image/Applications"
    dmg="$out/WhiteLauncher-$version-macOS-$arch.dmg"
    for attempt in 1 2 3 4; do
        if hdiutil create -ov -fs HFS+ -volname WhiteLauncher -srcfolder "$work/image" -format UDZO "$dmg"; then
            break
        fi
        sleep 5
    done
    hdiutil verify "$dmg"
    hdiutil attach -readonly -nobrowse -mountpoint "$work/mount" "$dmg"
    trap 'hdiutil detach "$work/mount"' EXIT
    codesign --verify --strict "$work/mount/WhiteLauncher.app"
    test -x "$work/mount/WhiteLauncher.app/Contents/MacOS/WhiteLauncher"
    test "$(readlink "$work/mount/Applications")" = /Applications

    hdiutil detach "$work/mount"
    trap - EXIT
else
    test "$(uname -m)" = x86_64
    tree="$work/root"
    install -Dm755 "$exe" "$tree/usr/bin/whitelauncher"
    install -Dm644 "$icon" "$tree/usr/share/icons/hicolor/512x512/apps/whitelauncher.png"
    desktop="$tree/usr/share/applications/whitelauncher.desktop"
    install -Dm644 distribution/desktop/whitelauncher.desktop "$desktop"
    desktop-file-validate "$desktop"
    for doc in LICENSE NOTICE.txt ATTRIBUTION.md; do
        install -Dm644 "$doc" "$tree/usr/share/doc/whitelauncher/$doc"
    done
    mkdir -p "$work/debian" "$work/control"
    cd "$work"
    touch debian/control
    deps=$(dpkg-shlibdeps -O -e"$tree/usr/bin/whitelauncher" | sed -n 's/^shlibs:Depends=//p')
    test -n "$deps"
    cat > control/control <<EOF
Package: whitelauncher
Version: $version
Architecture: amd64
Section: games
Priority: optional
Maintainer: Artemsku <Artemsku@users.noreply.github.com>
Homepage: https://github.com/Artemsku/WhiteLauncher
Depends: $deps, libx11-6, libxcursor1, libxi6, libxrandr2, libxkbcommon-x11-0, libwayland-client0, libgl1, libfontconfig1, libdbus-1-3, xdg-utils
Recommends: libdecor-0-plugin-1-cairo
Description: WhiteLauncher for Minecraft and WhiteClient
EOF
    deb="$out/whitelauncher_${version}_amd64.deb"
    mkdir debroot
    cp -a root/usr debroot/
    cp -a control debroot/DEBIAN
    dpkg-deb -Zxz --root-owner-group --build debroot "$deb"
    dpkg-deb --info "$deb"
    dpkg-deb -x "$deb" checkdeb
    cmp "$exe" checkdeb/usr/bin/whitelauncher
    cat > launcher.spec <<EOF
Name: whitelauncher
Version: $version
Release: 1
Summary: WhiteLauncher for Minecraft and WhiteClient
License: GPL-3.0-only
URL: https://github.com/Artemsku/WhiteLauncher
Requires: libX11, libXcursor, libXi, libXrandr, libxkbcommon-x11, libwayland-client.so.0()(64bit), libglvnd-glx, fontconfig, dbus-libs, xdg-utils
%description
Manage Minecraft instances and launch WhiteClient.
%install
mkdir -p %{buildroot}
cp -a "$tree/usr" %{buildroot}/
%files
/usr/bin/whitelauncher
/usr/share/applications/whitelauncher.desktop
/usr/share/icons/hicolor/512x512/apps/whitelauncher.png
/usr/share/doc/whitelauncher
EOF
    rpmbuild -bb --define "_topdir $work/rpmbuild" --define '__os_install_post %{nil}' --define '_build_id_links none' launcher.spec
    rpmfile="$out/whitelauncher-$version-1.x86_64.rpm"
    cp "$work"/rpmbuild/RPMS/x86_64/*.rpm "$rpmfile"
    rpm -K "$rpmfile"
    rpm -qpl "$rpmfile"
    mkdir checkrpm
    (cd checkrpm && rpm2cpio "$rpmfile" | cpio -id --quiet)
    cmp "$exe" checkrpm/usr/bin/whitelauncher
    ldd checkdeb/usr/bin/whitelauncher > linked.txt
    if grep "not found" linked.txt; then exit 1; fi
fi
cd "$out"
shasum -a 256 ./* > SHA256SUMS
shasum -a 256 -c SHA256SUMS
