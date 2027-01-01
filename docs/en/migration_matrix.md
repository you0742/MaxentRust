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
| Masking/Novel/MESS | Novel | not ported | in progress |
| Replicate analysis | replicates | not ported | in progress |
| Tools | density/tools | not ported | in progress |
| GUI | GUI | not ported | in progress |

Numerical verification: comparison against the Java original (maxent.jar) with the same
input and settings proceeds after `_jarout` is obtained.