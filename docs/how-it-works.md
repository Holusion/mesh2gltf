# How it works

mesh2gltf keeps geometry in files in a private disk workspace. It reads the source sequentially, then uses memory-mapped access to those files while building glTF. This allows a single object or primitive to exceed available RAM without holding the whole mesh on the heap.

## Conversion and memory use

[Disk-backed conversion](disk-backed-conversion.md) follows the pipeline from source parsing to final output. It explains which data stays on the heap, how memory mapping uses the operating system's page cache, and what consumes workspace disk space.

[Resource usage comparison](resource-usage-comparison.md) illustrates the practical tradeoffs against obj2gltf and Blender.

## Development and measurement

[Development](development.md) covers required checks, Khronos glTF validation, real-import memory monitoring and the documentation site.
