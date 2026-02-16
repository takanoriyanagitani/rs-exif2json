#!/bin/sh

iwebp=./path/to/image/file/with/exif/data.webp

cat "${iwebp}" |
    wasmtime \
        run \
        ./rs-exif2json.wasm \
        --max-bytes 1048576 |
        sort |
        jq -c
