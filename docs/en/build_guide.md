# Build guide

## Requirements

- Windows 10/11 x64
- Rust toolchain (pinned in `rust-toolchain.toml`)
- Cargo

There is no JVM, JRE, JDK, or JAR dependency. The final artifact is a native EXE.

## Build

```
cd maxent-rust
cargo build --release
```

Artifacts:
- `target/release/maxentrust-cli.exe` — command line
- `target/release/maxentrust-gui.exe` — egui GUI

## Tests

```
cargo test --release -p maxent-core
```

Four regression tests compare the Java baseline output with the Rust output.

## Run

Command line:
```
.\target\release\maxentrust-cli.exe -s <samples> -e <layers-dir> -o <out-dir> maximumbackground=1000
```

Main options:
- `jackknife`, `responsecurves` — jackknife and response curves
- `outputformat=cloglog|logistic|cumulative|raw` — output format
- `defaultprevalence=<value>` — default prevalence for the logistic transform
- `replicates=<n>`, `replicatetype=crossvalidate|bootstrap|subsample` — replicate analysis
- `projectionlayers=<dir>` — projection
- `betamultiplier=<value>`, `maximumiterations=<n>`, `convergence=<value>` — training parameters
- `randomseed=<value>` — training random seed
- `linear=`, `quadratic=`, `product=`, `threshold=`, `hinge=` — feature toggles

Auxiliary tools run when the first argument is a tool name. Example:
`maxentrust-cli.exe correlation grid1 grid2`.

The GUI picks the samples, layers, and output paths, adjusts the original parameters in
the settings dialog, and runs.