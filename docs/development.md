# Development

```sh
cargo fmt --check
RUSTFLAGS='-D warnings' cargo build --locked
cargo test --locked
cargo clippy --all-targets -- -D warnings
```

Tests cover coordinate precision, scientific notation, negative indices, UV seams, material parameters, mesh ranges, VRML defaults, concave polygons, one primitive per material under shuffled and interleaved face orders, 16/32-bit index selection, output cleanup, reference confinement and messages safe to show for untrusted files. The glTF writer uses Serde for metadata and a small binary writer, with no mesh-owning library or C/C++ dependency. CI builds and tests on Linux, macOS and Windows.

Optional format validation with Khronos's validator, for models that fit in memory (it loads the whole `.bin`):

```sh
npm install --prefix /tmp/mesh2gltf-validator gltf-validator
NODE_PATH=/tmp/mesh2gltf-validator/node_modules node tools/validate_gltf.cjs terrain.gltf
```

For a real import with Linux process-memory monitoring:

```sh
python3 tools/monitor_import.py input.obj destination/model.gltf --center --progress --tmp-dir destination
```

The monitor writes import logs, one-second RSS samples and a peak-memory report beside the model. RSS includes the mapped spools (evictable page cache); the anonymous figure is the importer's own heap.

## Documentation

The README, AGENTS.md and `docs/` are published as the documentation site by GitHub Pages, from the root of `main` (Jekyll with the Just the Docs theme, `_config.yml`), the same way as [meshtinker's](https://github.com/Holusion/meshtinker). Building from the root keeps the README as the home page, and every relative link between them working on the site as on GitHub.

- A new page gets its place in the navigation (`parent` and `nav_order`) in `_config.yml`'s `defaults`, without front matter.
- The site leaves the rest of the repository out: link to other files (sources, tests) by their GitHub URL.
- Theme overrides (colours, title font, favicon) are in `docs/_jekyll/`, and the title font, a Latin subset of Noto Serif, in `docs/fonts/`.
- [Usage](usage.md)'s options table follows `--help`: `tests/docs.rs` checks that it lists exactly the options `--help` declares, and that the README's usage block is the start of `--help`.

Preview the site with `bundle install && bundle exec jekyll serve`, and check its links with `htmlproofer --disable-external _site`.
