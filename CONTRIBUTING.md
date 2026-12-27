# Contributing

Issues and pull requests in Korean, English or Japanese are welcome. A short report with the station, direction and camera view is often enough to reproduce a problem.

This branch holds the macOS and iOS app. The web edition is on the [`feature/web`](https://github.com/2p31-1/seoul-subway-simulator/tree/feature/web) branch.

## Run a local copy

You need a Mac with Metal, the Xcode command line tools and the stable toolchain of rustup. From the repository root:

```sh
./native/metal/scripts/run.sh
```

For the iPhone and iPad app, see [native/ios](native/ios/README.md).

## Check a change

```sh
cd native/metal
cargo test --release --locked --target-dir target
./scripts/check.sh
```

1. For a route, train or platform change, try the affected section in both directions. Check the platform edge, door side and signs.
2. For a visual change, compare pictures from the same view, time and weather. `seoul-metal --capture` saves them without a window. See [the command line](native/metal/README.md#명령줄과-검사).
3. For audio or motion, include a short clip if possible.

In the pull request, explain what changed, how to reproduce it, which checks passed and what remains untested. Include the device and system version for graphics or performance reports. Keep unrelated changes separate.

## Assets and data

For each contribution, identify the creator, source, license or permission, required credit and edits. For a dataset, also record the release date, units and conversion steps. If redistribution rights are unclear, share a source link and describe the asset before uploading any files.

Keep the fictional operator and line names in gameplay and the original provider names in credits. Leave out credentials, personal information, build output and local caches. Use small synthetic examples when testing a new feed.
