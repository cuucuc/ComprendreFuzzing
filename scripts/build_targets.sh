#!/bin/sh
set -eu

cd "$(dirname "$0")/.."
mkdir -p build

CC=${CC:-clang}

$CC -O2 -c runtime/minifuzz_rt.c -o build/minifuzz_rt.o
$CC -g -O1 -fsanitize=address -c harness/driver.c -o build/driver.o
$CC -g -O1 -fsanitize=address -fsanitize-coverage=trace-pc-guard \
    targets/maze.c build/driver.o build/minifuzz_rt.o -o build/maze
echo build/maze
