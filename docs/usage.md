# Usage

```sh
mesh2gltf [OPTIONS] <file.obj|file.ply|file.wrl|file.vrml>
mesh2gltf --inspect [--root DIR] [--trusted] [--exact-paths] <file.obj|file.mtl|file.ply>
```

A conversion writes a `.gltf` file, a sibling `.bin` geometry buffer and any copied or converted textures. An output ending in `.glb` is instead a single file holding the geometry and every texture, up to the 4 GiB a GLB can hold. By default, the output uses the input's name with a `.gltf` extension.

- **Outputs are never overwritten**, and the destination directory must already exist. A failed conversion removes only the output files it created.
- **The workspace** holds the geometry while it is converted, in files on disk. It goes in the output's directory unless `--tmp-dir` names another, and is removed at the end. Keep it on a real disk with ample free space, not a temporary directory held in memory; an SSD helps with large models ([Disk-backed conversion](disk-backed-conversion.md)).
- **Units and axes:** coordinates are taken as metres, with no reprojection or unit conversion. `--up-axis z` turns a Z-up source into glTF's Y-up.
- **Georeferenced models** need no option: a model far from 0 compared with its size has its positions stored relative to a rounded origin near its center, and its node's translation puts it back in place. `--center` drops that position instead. The origin is recorded in the glTF's metadata either way ([Georeferenced coordinates](georeferenced-coordinates.md)).

## Options

| Option | Default | |
| --- | --- | --- |
| `-o`, `--output FILE` | the input's name, with `.gltf` | The `.gltf` to write, or a `.glb`. |
| `--center` | | Move the bounding box's center to 0, dropping the model's position. |
| `--up-axis AXIS` | `y` | The source's up axis, `y` or `z`. The output is Y-up. |
| `--images MODE` | `auto` | `auto`, `keep` the source references, or `copy` the images ([Textures](#textures)). A `.glb` embeds them. |
| `--no-color` | | Ignore vertex colors, keeping the material's color on untextured faces ([Vertex colors](#vertex-colors)). |
| `--tmp-dir DIR` | the output's directory | Where to create the workspace. |
| `--keep-tmp` | | Keep the workspace, for debugging. |
| `--trusted` | | Let the model refer to files outside its folder ([Untrusted models](untrusted-models.md)). |
| `--exact-paths` | | Follow references only to their written path, never by name. |
| `--inspect` | | Print, as JSON, the files an `.obj`, `.mtl` or `.ply` refers to, and convert nothing ([Checking an upload](untrusted-models.md#checking-an-upload)). |
| `--root DIR` | the input's folder | With `--inspect`: the folder references must stay in. |
| `--progress` | | Report reading and conversion progress on stderr ([Progress](logs.md#progress)). |
| `--log-level LEVEL` | `info` | Print stderr messages of this level and above: `trace`, `debug`, `info`, `warn` or `error` ([Logs](logs.md)). |
| `--log-format FMT` | `text` | Write stderr messages as `text`, or as `json` lines. |
| `-h`, `--help` | | Print the help. Without arguments, mesh2gltf prints it too. |

## Vertex colors

Vertex colors (OBJ `v x y z r g b`, PLY `red green blue`, VRML `Color` nodes) are only written on faces without a texture, where they replace the material's diffuse color (`Kd` or `diffuseColor`). A texture replaces them, so they are dropped on textured faces. `--no-color` drops them everywhere, which keeps the material's own color.

## Textures

JPG and PNG textures are used as they are. Other formats, such as BMP, TIFF, TGA or EXR, are converted to PNG, which is lossless and keeps alpha. Source images are never modified ([Images](images.md)).

- **`auto`:** textures stay in place when input and output share a folder and no conversion is needed; otherwise they are copied beside the output.
- **`keep`:** the output refers to the source images where they are; an image that needs converting is still written beside the output. It is a command-line error (exit code 2) with a `.glb`, and when the output's folder doesn't hold the images, unless `--trusted` is given.
- **`copy`:** every texture is copied beside the output.
