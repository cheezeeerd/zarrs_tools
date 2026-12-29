# zarrs_reencode

Reencode/rechunk a Zarr V2/V3 to a Zarr v3 array.

## Installation
`zarrs_reencode` packaged by default with `zarrs_tools` and requires no extra features.

### Prebuilt Binaries
```bash
# Requires cargo-binstall https://github.com/cargo-bins/cargo-binstall
cargo binstall zarrs_tools
```

### From Source
```bash
cargo install zarrs_tools
```

## Usage
See the [`zarrs_reencode` CLI reference](cli/zarrs_reencode.md), or run `zarrs_reencode --help`.

With `--data-type bool`, zero becomes `false` and every other numeric value, including NaN, becomes `true`.
Converting a boolean array to a numeric type gives 0 for `false` and 1 for `true`.
The same conversion applies to the fill value unless you supply `--fill-value`.

## Example
Reencode `array.zarr` (`uint16`) with:
 - a chunk shape of [32, 32, 32],
 - a shard shape of [128, 128, 0]
   - the last dimension of the shard shape will match the array shape to the nearest multiple of the chunk shape
 - level 9 blosclz compression with bitshuffling
 - an input chunk cache with a size of 1GB

```bash
zarrs_reencode \
--cache-size 1000000000 \
--chunk-shape 32,32,32 \
--shard-shape 128,128,0 \
--bytes-to-bytes-codecs '[ { "name": "blosc", "configuration": { "cname": "blosclz", "clevel": 9, "shuffle": "bitshuffle", "typesize": 2, "blocksize": 0 } } ]' \
array.zarr array_reencode.zarr
```
