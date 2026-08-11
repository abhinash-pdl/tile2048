# tile2048

A small GUI 2048-style tile‑merging game written in Rust using `macroquad`.

**License:** MIT — see [LICENSE](LICENSE)

Quick start
- Build from source (requires Rust toolchain):
```sh
git clone https://github.com/abhinash-pdl/tile2048
cd tile2048
./install.sh
# binary: target/release/tile2048
```
- Build Arch package (using the supplied `PKGBUILD`):
```sh
cd tile2048
# optionally update checksums: updpkgsums
makepkg -si
```

Packaging / AUR notes
- This repository includes a `PKGBUILD` for Arch packaging. It follows common
	Arch packaging guidelines (dependencies, license, install paths, and
	/usr/share/licenses layout).
- `PKGBUILD` runtime deps: `libx11`, `libxi`, `mesa` (optional features are
	documented as `optdepends` when applicable). The `alsa-lib` runtime dependency
	was removed because the produced binary does not link to ALSA.
- Ensure the `pkgver` in `PKGBUILD` matches the upstream release tag. When
	building from a tarball released on GitHub, prefer using an immutable git
	object hash for VCS sources if you plan to publish the package to the
	official repos.

Arch quality checks
- Verify license and dependency obligations with:
```sh
cargo install cargo-license
cargo license --avoid-dev-deps
```
- Check the built package with `namcap` and `pkgctl` (if available):
```sh
namcap tile2048-*.pkg.tar.zst
pkgctl license check .
```

Contributing
- Please open issues or PRs on GitHub. When submitting packaging changes,
	follow the Arch packaging guidelines (check `PKGBUILD` for style, fields,
	checksums, and optdepends).

Contact
- Maintainer: Avinas (Abhinash Poudel)

-----
This README focuses on building and packaging. See the project source for
usage and development notes.
