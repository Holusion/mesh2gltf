# Logs and exit codes

Data goes to stdout (only `--inspect` writes any), and every message to stderr: what the conversion did, its progress with `--progress`, counted warnings, and the error that ends a failed run. `--log-level` and `--log-format` take meshtinker's values, so that a caller running both can pass the same ones and read both the same way:

- `--log-level <trace|debug|info|warn|error>` prints messages of this level and above; the default is `info`. These are eCorpus's task log levels. mesh2gltf writes only `info`, `warn` and `error` messages, so `trace` and `debug` show what `info` does. `warn` keeps warnings and the error, and `error` only the error.
- `--log-format json` writes each message as one JSON object per line:

```json
{"level":"info","message":"Wrote model.gltf (1 triangles, 1 meshes, 80 bytes of geometry)"}
{"level":"warn","message":"unsupported OBJ records omitted: 1, for example curv"}
{"level":"error","message":"Output .gltf, .glb or .bin already exists; choose a new output path","code":"environment"}
```

## Progress

With `--progress`, a long stage reports how far it is about every 100 MB read or million faces, as an `info` message with two more fields, so that a caller can show a bar per stage rather than print each line:

```json
{"level":"info","message":"Converted 2000000 faces, 159999984 binary bytes (40%)","progress":0.4,"stage":"write"}
```

`progress` is the fraction of the stage done, from 0 to 1, and `stage` says which one: `read` (the input), `spool` (the OBJ mesh2gltf writes from a VRML input), `group` (sorting faces by object and material), `smooth` (generating normals) and `write` (the geometry). Stages come in that order, each when the model needs it, and a bar goes back to 0 with each new one. In text, the percentage ends the message.

## Fields and codes

`level` and `message` are always there; the message is the text line without its `Warning:` or `Error:`, cleaned in the same way. `code` is a stable code for callers, who can map it to a localized message. The error that ends a run always has one: `rejected`, `usage`, `resource` or `environment`, as its exit code below, or `internal` for a panic. These warnings have one too, and others may get one later:

| Code | Warning |
| ---- | ------- |
| `unsupported-record` | An OBJ record mesh2gltf doesn't read, such as `curv` or `l` |
| `unsupported-property` | An MTL or PLY property mesh2gltf doesn't read, such as an MTL `bump` or a PLY scalar field |
| `unsupported-element` | A PLY element other than `vertex` and `face`, such as `edge` |
| `undefined-material` | `usemtl` names a material no library defines |
| `too-few-corners` | Faces with fewer than three corners: lines and points |
| `zero-area-face` | Faces with zero area |
| `missing-texture-coordinates` | Faces with a textured material have no UVs |
| `textured-vertex-colors` | Faces with both vertex colors and a texture |
| `fully-transparent-material` | Materials that are fully transparent (`d 0` or `Tr 1`) |
| `reference-path-not-found` | References that lead to no file at their written path |

A code names the problem, not what mesh2gltf does about it, which the message says: the same code can come from several formats, and keeps its meaning if the handling changes.

## Exit codes

| Code | Meaning |
| ---- | ------- |
| 0 | Success |
| 1 | The input was rejected, including an input that isn't `.obj`, `.ply`, `.wrl` or `.vrml`, a PLY without faces (point clouds aren't supported), and a model too large for a `.glb` |
| 2 | The command line is wrong, including `--inspect` with a conversion option such as `-o`, a `--root` that doesn't hold the input, `--images keep` with a `.glb`, or with an output folder that doesn't hold the input's images |
| 3 | A resource limit was reached: the disk is full, or a quota or file-size limit |
| 4 | Another problem with the machine, such as permissions, a missing output directory or an output that already exists |
| 101 | Internal error (a panic) |

Codes 3 and 4 mean the file itself may be fine, and a retry elsewhere can succeed. Every failure exits through the same cleanup. A file-size limit (`ulimit -f`) only gives code 3 if SIGXFSZ is ignored, for instance with `trap '' XFSZ` before starting mesh2gltf: otherwise the signal kills the process and leaves its workspace and partial output behind.
