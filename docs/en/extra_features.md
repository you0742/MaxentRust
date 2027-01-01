# Extra features

This document collects the features added during the port that the original Java
MaxEnt 3.4.4 does not have. The original remains the only behavioral reference, and the
extra features live only in the GUI (maxentrust-gui) and the build step, so they do not
change the original computation, output files, or log structure. Code references are
`crates/maxentrust-gui/src/main.rs`, `crates/maxent-core/src/engine.rs`, and
`crates/maxent-core/src/viewer.rs`.

## Presets

The bottom bar has a preset selection combo, a name field, a Save button, and a Delete
button. Saving writes the current samples file, environmental layers, output folder,
projection, and all environment settings to `presets/<name>.ini`; loading restores the
settings and the four paths together. If the name field is empty, the save goes to the
currently selected preset, and the combo lists the .ini names in the presets folder
sorted. The Delete button removes the selected preset's .ini and clears the selection;
it is disabled when nothing is selected. The file is written with CRLF line endings.

## Multi-core

The bottom bar has a Single-core/Multi-core combo and a worker count combo (Auto, 2-6).
The worker count used for the run is 1 in single-core and, in multicore, the smaller of
the worker cap and the chosen number. The cap is the smallest of the physical core
count, one per 4GB of available memory, and 6 (`engine::worker_cap`). The run thread
passes the worker count to the engine and each worker owns one progress slot. The
progress area draws one bar per worker, three per row, and the row count is the smaller
of the worker count and the replicate count. The Analysis Cancel button stops the run, and the
bars stay at 100% after it ends.

## Theme

The bottom bar has an Auto/Light/Dark combo. Auto reads the Windows `AppsUseLightMode`
registry value every five seconds and follows it. Light uses the Java Swing gray palette
(panel #F0F0F0, selection blue #316AC5); Dark uses an OLED palette (background #0F172A,
accent #22C55E). The theme is reapplied to the egui context whenever it changes.

## Korean font

The egui default font has no Hangul glyphs, so at startup the system `malgun.ttf` is
loaded into both the proportional and monospace families. If the font file is missing,
the program runs with the default font.

## Settings persistence

If `maxent.ini` exists in the working directory, it is read as the initial settings at
startup. Saving writes the Java GetIniValueParser `[maxent]` section format, and the
older section-less format is also read. The settings include all environment parameters
and the multicore and worker count fields. The settings dialog has only OK and Cancel;
pressing OK applies the settings and saves them to `maxent.ini` at the same time.

## Overwrite confirmation

When askoverwrite is on, the run first checks whether the species output files (.html,
_0.asc, .lambdas) exist and, if so, shows a confirmation window. After confirmation it
deletes the old outputs starting with the species name in the output folder and the
plots folder, then runs. The condition matches the Java overwrite confirmation.

## Viewer

The View button opens a viewer window that ports the Java density.View to egui. It
selects a .asc or .mxe from the output folder or picks one through a file window, and
has pan, zoom, and recenter buttons plus the row, column, and value of the clicked
cell. When the prediction grid has sibling `.lambdas` and `_sampleAverages.csv`, the
clicked point's logit and per-variable contributions are printed together, reproducing
the Java Explain.

## Help

The Help button opens an info window with the version and the port origin.

## Projection-only runs

A "Projection only" checkbox sits on the theme row, right after the Auto combo.
When checked, Run skips training and projects with the `<species>.lambdas`
coefficients file already in the output directory; the overwrite dialog is
skipped too because nothing is deleted. If the base model is missing, it trains
again. The coefficients are rebuilt
into the same feature chains as training (`Engine::from_lambdas`), so the
predictions match the trained model, and the point set is redrawn in the
training order (`Engine::collect_pts`) so MESS and entropy stay identical. The
original Java program has no such option.

## Projection folder choice

Picking a folder with the projection Browse expands it into the leaf subfolders
that directly contain .asc files and opens a checkbox dialog (all checked by
default; uncheck what to exclude). Projection results are written into
subfolders under the output directory that mirror the selected root's structure.
The relative path starts at the selected folder's name, so the output mirrors
the whole subtree under that name. One worker (up to four) takes each folder and
projects in parallel; interrupted runs skip already-merged folders. Summary
files are named `<species>_<folder>_avg.asc` and per-replicate projections
write no HTML. Browse replaces the path instead of accumulating. When more
than 100 leaves are found, the status line
shows the count so over-projection is visible. The expansion rule is
`expand_projection`, covered by a unit test against the real data folders. The
original Java program has no such option.

## Build icon

The `build.rs` of maxentrust-cli and maxentrust-gui inserts `assets/icon.ico` into the
executable resource with winres. The icon is drawn by `assets/make_icon.py`, which also
saves icon.png, icon.ico (16-256px), and icon.rgba (256x256 raw RGBA). The GUI passes
the compiled-in icon.rgba to the eframe viewport as the window icon, so the title bar
and taskbar icons show the same picture.