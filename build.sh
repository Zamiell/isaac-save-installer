#!/bin/bash

set -euo pipefail # Exit on errors and undefined variables.

# Get the directory of this script:
# https://stackoverflow.com/questions/59895/getting-the-source-directory-of-a-bash-script-from-within
DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" >/dev/null 2>&1 && pwd )"

cd "$DIR"

# Get the name of the executable from the package name, since the directory may have been cloned
# under a different name.
EXE_NAME="$(grep -m1 '^name' Cargo.toml | cut -d '"' -f 2)"

cargo build --release

# The executable only has an ".exe" extension on Windows.
EXE_SUFFIX=""
if [[ "${OS:-}" == "Windows_NT" ]]; then
  EXE_SUFFIX=".exe"
fi

echo "Successfully built: ./target/release/$EXE_NAME$EXE_SUFFIX"
