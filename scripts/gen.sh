#!/usr/bin/env bash
set -e
if ! git_path=$(git rev-parse --show-toplevel); then
    1>&2 echo -e "$(pwd) is not not in a git repo"
    exit 1
fi

certs_dir=${git_path}/certs
rm -rf ${certs_dir}
mkdir -p ${certs_dir}

# generate self-signed ca-cert
cargo run -- gen -d certs -s --ca -f --self-signed --common-name "FOO BAR" --alt-name-ip "192.168.1.20"  "FOO BAR" -o ${certs_dir}

openssl x509 -text -noout -in ${certs_dir}/foo-bar.pem
openssl pkey --inform PEM -pubout -pubin -text -in ${certs_dir}/foo-bar.public.key
openssl pkey --inform PEM -text -in ${certs_dir}/foo-bar.private.key
bat "${certs_dir}/foo-bar.spec.yaml"
