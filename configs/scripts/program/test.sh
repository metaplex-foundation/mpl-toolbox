#!/bin/bash

# Stop at the first failing test run (including through the solfmt pipe), so a
# failure is not hidden by a later run that passes.
set -eo pipefail

SCRIPT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" &>/dev/null && pwd)
OUTPUT="./programs/.bin"
# go to parent folder
cd $(dirname $(dirname $(dirname $SCRIPT_DIR)))

if [ ! -z "$PROGRAM" ]; then
    PROGRAMS='["'${PROGRAM}'"]'
fi

if [ -z "$PROGRAMS" ]; then
    PROGRAMS="$(cat .github/.env | grep "PROGRAMS" | cut -d '=' -f 2)"
fi

# default to input from the command-line
ARGS=$*

# command-line arguments override env variable
if [ ! -z "$ARGS" ]; then
    PROGRAMS="[\"${1}\"]"
    shift
    ARGS=$*
fi

PROGRAMS=$(echo $PROGRAMS | jq -c '.[]' | sed 's/"//g')

WORKING_DIR=$(pwd)
SOLFMT="solfmt"
export SBF_OUT_DIR="${WORKING_DIR}/${OUTPUT}"

for p in ${PROGRAMS[@]}; do
    cd ${WORKING_DIR}/programs/${p}

    if [ ! "$(command -v $SOLFMT)" = "" ]; then
        CARGO_TERM_COLOR=always cargo test-sbf --sbf-out-dir ${WORKING_DIR}/${OUTPUT} ${ARGS} 2>&1 | ${SOLFMT}
    else
        RUST_LOG=error cargo test-sbf --sbf-out-dir ${WORKING_DIR}/${OUTPUT} ${ARGS}
    fi

    # Integration tests live in a separate crate (own workspace and lock file,
    # solana-program-test 4.x) that loads the program built above from
    # SBF_OUT_DIR. It shares the repository's target directory so CI's
    # dependency cache covers it.
    if [ -f "${WORKING_DIR}/programs/${p}/program-tests/Cargo.toml" ]; then
        cd ${WORKING_DIR}/programs/${p}/program-tests
        if [ ! "$(command -v $SOLFMT)" = "" ]; then
            CARGO_TERM_COLOR=always cargo test --target-dir ${WORKING_DIR}/target ${ARGS} 2>&1 | ${SOLFMT}
        else
            RUST_LOG=error cargo test --target-dir ${WORKING_DIR}/target ${ARGS}
        fi
    fi
done