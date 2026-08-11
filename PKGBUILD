# Maintainer: Avinas (Abhinash Poudel) <you@example.com>

pkgname=tile2048
pkgver=0.1.0
pkgrel=1
pkgdesc="A 2048 tile-merging game written in Rust with macroquad"
arch=('x86_64')
url="https://github.com/abhinash-pdl/tile2048"
license=('MIT')
depends=('libx11' 'libxi' 'mesa')
makedepends=('cargo')

# AUR builds happen on other people's machines via makepkg, which downloads
# whatever's listed here — it can't see files sitting on your disk. So instead
# of source=(), point at a real, versioned tag on GitHub. makepkg fetches this
# tarball, extracts it, and $srcdir becomes "$pkgname-$pkgver" from inside it.
source=("$pkgname-$pkgver.tar.gz::https://github.com/abhinash-pdl/tile2048/archive/refs/tags/v$pkgver.tar.gz")

# Placeholder — real value MUST be filled in before submitting (see below).
sha256sums=('SKIP')

build() {
    cd "$pkgname-$pkgver"
    cargo build --release --locked
}

package() {
    cd "$pkgname-$pkgver"

    install -Dm755 "target/release/tile2048" "$pkgdir/usr/bin/tile2048"
    install -Dm644 "tile2048.desktop" "$pkgdir/usr/share/applications/tile2048.desktop"
    install -Dm644 "tile2048-icon.svg" "$pkgdir/usr/share/icons/hicolor/128x128/apps/tile2048.svg"
    # Install license if present in the extracted source or nearby (local copy).
    for _lic in LICENSE ../LICENSE "$srcdir/../LICENSE"; do
        if [ -f "$_lic" ]; then
            install -Dm644 "$_lic" "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
            break
        fi
    done

    sed -i 's|__HOME__/.local/bin/tile2048|/usr/bin/tile2048|' \
        "$pkgdir/usr/share/applications/tile2048.desktop"
}
