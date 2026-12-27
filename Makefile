fetch: cls
	cargo run -- fetch github.com

info-bat: cls
	cargo run -- info ../dns-server/full-config.cer | bat

info: cls
	cargo run -- info ../dns-server/full-config.cer

all: cls
	cargo run --

cls:
	1>&2 echo -en "\x1b[2J\x1b[3J\x1b[H"

.PHONY: all cls info info-bat
