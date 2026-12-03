# Installing and building

The README has the short install, for Linux. This page has the other systems, and building from source.

## Releases

Each [release](https://github.com/Holusion/mesh2gltf/releases) has an archive per system, `mesh2gltf-v<version>-<target>`, holding one folder with the `mesh2gltf` executable, its `LICENSE` and the README:

| System | Archive | Runs on |
| --- | --- | --- |
| Linux, x86_64 | `x86_64-unknown-linux-gnu.tar.gz` | glibc 2.34 and later: Debian 12, Ubuntu 22.04, RHEL 9 and later |
| macOS, Apple silicon | `aarch64-apple-darwin.tar.gz` | |
| Windows, x86_64 | `x86_64-pc-windows-msvc.zip` | |

The executable needs nothing else: put it in a folder on `PATH`. On Linux, without root, extract it in `~/.local/bin` instead of `/usr/local/bin`, with no `sudo`; that folder has to be on `PATH`. On macOS, the same command works with the macOS archive, without `--wildcards`:

```sh
v=0.2.0   # the latest release
curl -L https://github.com/Holusion/mesh2gltf/releases/download/v$v/mesh2gltf-v$v-aarch64-apple-darwin.tar.gz \
  | sudo tar -xz -C /usr/local/bin --strip-components=1 '*/mesh2gltf'
```

To update, install the new release over the old one. To uninstall, remove the executable.

## Building from source

With [Rust and Cargo](https://www.rust-lang.org/tools/install), from a checkout of the repository:

```sh
cargo install --path . --locked
```

`mesh2gltf` then goes in `~/.cargo/bin`. [Development](development.md) has the checks to run before committing.
