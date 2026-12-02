PWD := $(CURDIR)

APK_PACKAGE_NAME ?= mylife-home-core
APK_PACKAGE_VERSION ?= $(shell cargo metadata --no-deps --quiet --format-version 1 | jq -r '.packages[] | select(.name == "mylife-home-core") | .version')
APK_PACKAGE_RELEASE ?= 0
APK_ARCH ?= aarch64
APK_RUST_TARGET ?= aarch64-unknown-linux-musl
APK_ALPINE_VERSION ?= 3.20
APK_KEY_DIR ?= $(abspath $(CURDIR)/../../lan-scripts/secrets/abuild)
APK_KEY_NAME ?= mylife-home-builder.rsa
APK_REPOSITORY ?= http://rpi-alpine-packages.apps.mti-team2.dyndns.org

.PHONY: run build cross-build apk-build apk-publish

run:
	cargo run --manifest-path mylife-home-core/Cargo.toml

build:
	cargo build --release --manifest-path mylife-home-core/Cargo.toml

cross-build:
	rustup target add $(APK_RUST_TARGET)
	cargo build --release --target $(APK_RUST_TARGET) --manifest-path mylife-home-core/Cargo.toml

# abuild only packages, so it runs on the host with CARCH set to the target,
# and trusts the public key because it indexes what it has just signed.
apk-build: cross-build
	cp ../target/$(APK_RUST_TARGET)/release/$(APK_PACKAGE_NAME) alpine/$(APK_PACKAGE_NAME)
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

include $(dir $(lastword $(MAKEFILE_LIST)))../rust.mk
