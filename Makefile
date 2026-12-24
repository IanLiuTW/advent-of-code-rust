# Usage:
# Make sure the session credential is setup as instructed in the README.
# `make 1` picks day 1 and watches its tests. The commands below then use that day in any terminal.
# To use another day once, run `d=05 make <COMMAND>`.

DAYS := $(shell seq 1 25)
d ?= $(shell cat .day 2>/dev/null)

.PHONY: $(DAYS) create test solve solve1 solve2 submit1 submit2

$(DAYS):
	@printf '%02d\n' $@ > .day
	@d=$$(cat .day) bacon

create:
	cargo scaffold $(d) --download
test:
	cargo test --bin $(d) -- --nocapture
solve:
	cargo solve $(d)
solve1:
	cargo run --bin $(d) -- --part 1
solve2:
	cargo run --bin $(d) -- --part 2
submit1:
	cargo solve $(d) --submit 1
	cargo download $(d)
submit2:
	cargo solve $(d) --submit 2
