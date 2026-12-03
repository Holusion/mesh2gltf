# mesh2gltf

A command-line tool for converting very large OBJ, PLY and VRML meshes to glTF 2.0. It handles georeferenced coordinates and models [larger than available RAM](docs/resource-usage-comparison.md), using a disk workspace.

## Installing

Binaries for Linux (x86_64), macOS (Apple silicon) and Windows (x86_64) are on the [releases](https://github.com/Holusion/mesh2gltf/releases) page. To install one on Linux, in `/usr/local/bin`:

```sh
v=0.2.0   # the latest release
curl -L https://github.com/Holusion/mesh2gltf/releases/download/v$v/mesh2gltf-v$v-x86_64-unknown-linux-gnu.tar.gz \
  | sudo tar -xz -C /usr/local/bin --strip-components=1 --wildcards '*/mesh2gltf'
mesh2gltf --help
```

[Installing and building](docs/installing.md) has the other systems, and building from source.

## Converting a model

```sh
mesh2gltf model.obj                          # writes model.gltf, model.bin and the textures
mesh2gltf scan.ply -o scan.glb               # one file, textures included
mesh2gltf terrain.wrl --up-axis z -o terrain.gltf
mesh2gltf building.obj --center              # drop the model's geographic position
```

- **Faithful output:** geometry, normals, texture coordinates, vertex colors and materials are kept, as far as glTF can hold them. Unsupported data is left out with one counted warning, rather than failing a long import ([Conversion](docs/conversion.md)).
- **Any size:** geometry goes through a workspace on disk, beside the output by default, so a model can be larger than the machine's memory. Keep it on a real disk with free space ([How it works](docs/how-it-works.md)).
- **Georeferenced models need no option:** a model far from 0 keeps its detail and its place ([Georeferenced coordinates](docs/georeferenced-coordinates.md)).

## Usage

```console
$ mesh2gltf --help
Usage: mesh2gltf [OPTIONS] <file.obj|file.ply|file.wrl|file.vrml>
       mesh2gltf --inspect [--root DIR] [--trusted] [--exact-paths] <file.obj|file.mtl|file.ply>
```

[Usage](docs/usage.md) has the options. In short:

- Outputs are never overwritten, the output's directory must exist, and a failed conversion removes what it wrote.
- A model may only refer to files inside its own folder, unless `--trusted` is given. `--inspect` lists the files a model needs, for uploads ([Untrusted models](docs/untrusted-models.md)).
- Data goes to stdout (only `--inspect` writes any), and messages to stderr, as text or JSON lines ([Logs and exit codes](docs/logs.md)).
- Exit codes: 0 success, 1 input rejected, 2 wrong command line, 3 a resource limit reached (disk, quota), 4 another problem with the machine, 101 internal error.

## License

Apache-2.0. See [LICENSE](https://github.com/Holusion/mesh2gltf/blob/main/LICENSE).
