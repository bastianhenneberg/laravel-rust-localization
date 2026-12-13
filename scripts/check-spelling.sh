#!/usr/bin/env bash
# Fails on British spellings in the code, its docs and the README, which are written in US English. The changelog and
# the upgrade notes keep what earlier releases said.
set -euo pipefail

root=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
cd "$root"

british='recognis|normalis|capitalis|organis|initialis|serialis|authoris|customis|optimis|summaris|prioritis|'
british+='categoris|standardis|utilis|sanitis|tokenis|memoris|visualis|analys(e|es|ed|ing)\b|localis(e|ed|es|ing|ation)|'
british+='colour|behaviour|favour|honour|centre|cancell(ed|ing)|labell(ed|ing)|travell(ed|ing|er)|modell(ed|ing)|catalogue|licence|misspelt|whilst'

if git grep -n -i -E "$british" -- src tests js README.md Cargo.toml; then
    echo "British spelling above: write it in US English." >&2
    exit 1
fi
