# Migration matrix

Java-to-Rust mapping per feature and verification status.

| Feature | Java | Rust | Status |
|---|---|---|---|
| Presence data reading | SampleSet | samples.read_points | done |
| Environmental variable reading | GridSetFromFile | grid.from_asc | done |
| Feature generation | makeFeatures | engine.fit | done |
| Regularization beta | autoSetBeta | engine.fit | done |
| Training | Sequential | sequential | done |
| AUC | getAUC | space.auc | done |
| Prediction grid | Project | engine.suitability | done |
| Response curves | responsePlotData | engine.response | done |
| Contributions | contribution | engine.contribution | done |
| Output files | Runner | output | done |
| Clamping/extrapolation | ClampedFeature | features.clamped | done |
| Masking/Novel/MESS | Novel | engine.mess | done |
| Replicate analysis | replicates | engine replicate analysis | done |
| Tools | density/tools | tools subcommands | done |
| GUI | GUI | maxentrust-gui | done |

Numerical verification is complete; the results are in `docs/test_report.md` and
`docs/consistency_report.md`.