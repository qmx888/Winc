#!/usr/bin/env bash
set -euo pipefail
cargo test --workspace --locked --no-fail-fast -- --skip git::sync::tests::commits_pushed_by_others_are_pulled_before_pushing
