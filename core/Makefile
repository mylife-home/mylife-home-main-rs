PWD := $(CURDIR)

APK_PACKAGE_NAME ?= mylife-home-core
APK_PACKAGE_VERSION ?= $(shell cargo metadata --no-deps --quiet --format-version 1 | jq -r '.packages[] | select(.name == "mylife-home-core") | .version')
APK_PACKAGE_RELEASE ?= 0
APK_ARCH ?= aarch64
APK_RUST_TARGET ?= aarch64-unknown-linux-musl
APK_ALPINE_VERSION ?= 3.20
APK_RUST_IMAGE ?= rust:1.93.1-alpine3.22
APK_ZIGBUILD_VERSION ?= 0.24.1
APK_KEY_DIR ?= $(abspath $(CURDIR)/../../lan-scripts/secrets/abuild)
APK_KEY_NAME ?= mylife-home-builder.rsa
APK_REPOSITORY ?= http://rpi-alpine-packages.apps.mti-team2.dyndns.org

.PHONY: run build cross-build apk-build apk-publish rpi-update

run:
	cargo run --manifest-path mylife-home-core/Cargo.toml

build:
	cargo build --release --manifest-path mylife-home-core/Cargo.toml

# Several dependencies carry C code, ring above all, so an aarch64 musl binary
# needs a cross-toolchain that rustup does not provide. zig is that toolchain
# and it stays in the container: the image is stock, the source is mounted
# read-only, the target directory lives in the container's own writable layer,
# and the run leaves nothing behind but the binary it copies out.
cross-build:
	docker run --rm \
	  -v "$(abspath $(CURDIR)/..):/src:ro" \
	  -v "$(CURDIR)/alpine:/out" \
	  -e CARGO_TARGET_DIR=/build \
	  $(APK_RUST_IMAGE) sh -ec '\
	    apk add --no-cache zig xz >/dev/null; \
	    wget -qO /tmp/zigbuild.tar.xz https://github.com/rust-cross/cargo-zigbuild/releases/download/v$(APK_ZIGBUILD_VERSION)/cargo-zigbuild-x86_64-unknown-linux-musl.tar.xz; \
	    tar -xJf /tmp/zigbuild.tar.xz -C /usr/local/bin --strip-components=1 cargo-zigbuild-x86_64-unknown-linux-musl/cargo-zigbuild; \
	    rustup target add $(APK_RUST_TARGET); \
	    cargo zigbuild --release --locked --target $(APK_RUST_TARGET) --manifest-path /src/core/mylife-home-core/Cargo.toml; \
	    install -m755 /build/$(APK_RUST_TARGET)/release/$(APK_PACKAGE_NAME) /out/$(APK_PACKAGE_NAME); \
	    chown $(shell id -u):$(shell id -g) /out/$(APK_PACKAGE_NAME)'

# abuild only packages, so it runs on the host with CARCH set to the target,
# and trusts the public key because it indexes what it has just signed.
apk-build: cross-build
	docker run --rm \
	  -v "$(CURDIR)/alpine:/pkg" \
	  -v "$(APK_KEY_DIR):/keys:ro" \
	  -e PKGVER=$(APK_PACKAGE_VERSION) \
	  -e PKGREL=$(APK_PACKAGE_RELEASE) \
	  alpine:$(APK_ALPINE_VERSION) sh -ec '\
	    apk add --no-cache abuild >/dev/null; \
	    cp /keys/$(APK_KEY_NAME).pub /etc/apk/keys/; \
	    cd /pkg && rm -rf out; \
	    CARCH=$(APK_ARCH) PACKAGER_PRIVKEY=/keys/$(APK_KEY_NAME) abuild -d -F -P /pkg/out; \
	    chown -R $(shell id -u):$(shell id -g) /pkg/out'

apk-publish: apk-build
	curl --fail --silent --show-error --upload-file alpine/out/$(APK_ARCH)/$(APK_PACKAGE_NAME)-*.apk $(APK_REPOSITORY)/publish

# Installs the published package on one Pi, named by RPI rather than given as
# an argument, which make would take for a second target to build.
rpi-update:
	@test -n "$(RPI)" || { echo "set RPI, e.g. make rpi-update RPI=rpi-dev-home-main"; exit 1; }
	@if ssh root@$(RPI) "sh -ec ' \
	  apk update || true; \
	  apk version -l \< $(APK_PACKAGE_NAME) | tail -n +2 | grep -q . || exit 0; \
	  rc-service $(APK_PACKAGE_NAME) stop; \
	  apk upgrade $(APK_PACKAGE_NAME); \
	  rc-service $(APK_PACKAGE_NAME) start; \
	  rc-service $(APK_PACKAGE_NAME) status; \
	  lbu commit -d'"; then \
	  printf '\033[0;32m%s is up to date\033[0m\n' '$(RPI)'; \
	else \
	  printf '\033[0;31m%s was not updated\033[0m\n' '$(RPI)'; \
	  exit 1; \
	fi

include $(dir $(lastword $(MAKEFILE_LIST)))../rust.mk
