# mylife-home-main-rs

MyLife Home Main, Rust implementation. Four components: `common`, `core`,
`studio`, `ui`.

## Checks

Each covers the whole workspace, from any directory.

```bash
make lint
make test
make fmt
```

## Run locally

```bash
make -C core run
make -C studio run     # http://localhost:8002
make -C ui run         # http://localhost:8001
```

## Actor console

Live view of the actor system: supervision tree, throughput, mailbox
backpressure, restarts, deadlocks.

```bash
cargo install kameo_console
kameo-console 127.0.0.1:9999
```

Every component serves it on `127.0.0.1:9999`, so running two at once needs
one of them moved:

```bash
KAMEO_CONSOLE_LISTEN_ADDRESS=127.0.0.1:9998 make -C studio run
```

Deployed, the `studio` and `ui` containers serve it on `0.0.0.0:9999`, so a
port-forward to the pod reaches it. The core's Alpine configuration sets no
address, so there is no console on the Pi.

## Release

```bash
make -C core apk-publish
make -C studio docker-publish
make -C ui docker-publish
```

## Deploy

```bash
make -C core rpi-update RPI=rpi-dev-home-main
make -C core rpi-update RPI=rpi-home-main
```
