all:
	make build && make image && make run
build:
	cargo +nightly build --target=x86_64-rust_os.json -Zjson-target-spec
image:
	cargo +nightly bootimage --target=x86_64-rust_os.json -Zjson-target-spec
run:
	qemu-system-x86_64 -drive format=raw,file=target/x86_64-rust_os/debug/bootimage-rust_os.bin