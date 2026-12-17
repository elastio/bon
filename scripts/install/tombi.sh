#!/usr/bin/env bash

set -euo pipefail

. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

: "${TOOL_VERSION:=1.11.4}"

# The release has only musl binaries for Linux
target=${triple_rust/%linux-gnu/linux-musl}

base_url=https://github.com/tombi-toml/tombi/releases/download/v$TOOL_VERSION
file_stem=tombi-cli-$TOOL_VERSION-$target

if [[ $os == windows ]]; then
    download_and_decompress "$base_url/$file_stem.zip" tombi.exe
else
    download_and_decompress "$base_url/$file_stem.tar.gz" --strip-components=1 "$file_stem/tombi"
fi

move_exe_to_path tombi
