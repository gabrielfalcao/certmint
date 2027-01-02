#!/usr/bin/env bash

set -umeTE
set +f
set -o pipefail
unset IFS
export IFS=$'\n'

declare -- script_name="$(basename "${BASH_SOURCE[0]}")"
declare -- script_path="$(2>/dev/random 1>/dev/random cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# python -c 'print(":".join([f"{hx:02X}" for hx in map(ord, "The𝒞ℒÅ$$ÿ L33T G")]))'
# '54:68:65:01:D4:9E:21:12:C5:24:24:FF:20:4C:33:33:54:20:47'

declare -- domain_name="t1-g.internal"
declare -- ca_cert_filename="${domain_name/./-}.pem"

declare -a gen_command=(
    cargo run -- gen
    --ca
    # --ca-pem t1.ca.pem
    # --ca-key t1.ca.key
    --self-signed
    --organization-name 'T1-G'
    --common-name 'Internal Trust Services'
    --serial-number '66:F2:3D:AF:87:DE:8B:B1:4A:EA:0C:57:31:01:C2:EC'
    --country-name 'US'
    --locality-name 'New York'
    --state-or-province-name 'New York'
    --server-auth

    --not-after-days 4018
    "${domain_name}"
)
declare -a info_command=(
    cargo run -q -- info
    "${ca_cert_filename}"
)

cls() {
    1>&2 echo -en "\x1b[2J\x1b[3J\x1b[H"
}
declare -i code=0
if [ ! -e "${ca_cert_filename}" ]; then
    if ${gen_command[@]}; then
        code=0
    else
        code=$?
    fi
else
    1>&2 echo -e "\x1b[1;38;2;234;105;48mnot generating \x1b[1;38;2;240;210;122mca cert because file already exists: \x1b[1;38;2;88;126;240m${ca_cert_filename}\x1b[0m"
fi

#${info_command[@]}
