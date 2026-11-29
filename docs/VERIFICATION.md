# Verification evidence

The Linux x86_64 integration run used Rust 1.88.0. Formatting, locked all-target checking, all three unit tests, and Clippy with warnings denied passed. The independent consumer opened its native window on a virtual X11 display.

## Merged native baseline

Localwright PR #18 was merged as `8e42f3feec829278fc4acc317da16ab909d10290`. The tested PR head `08629885492f81f8e760bad9723cbcc3d2592969` passed Quick, Integration, and all five hosted native jobs in run `46045388296` / `46045388232`:

- [Linux x64](https://github.com/ahmad-v/localwright/actions/runs/46045388296/job/140663359382)
- [Linux ARM64](https://github.com/ahmad-v/localwright/actions/runs/46045388296/job/140663359287)
- [Windows x64](https://github.com/ahmad-v/localwright/actions/runs/46045388296/job/140663359329)
- [Windows ARM64](https://github.com/ahmad-v/localwright/actions/runs/46045388296/job/140663358871)
- [macOS Apple Silicon](https://github.com/ahmad-v/localwright/actions/runs/46045388296/job/140663359127)
- [Quick Check](https://github.com/ahmad-v/localwright/actions/runs/46045388242/job/140663239615)
- [Integration](https://github.com/ahmad-v/localwright/actions/runs/46045388232/job/140663255598)

These are hosted build and automated integration results for the tested commit. They do not verify physical audio devices, screen-reader behavior, or all consumer workflows. The multiple-project-tabs feature is on a subsequent branch and is not included in these results.

The GitHub check workflow defines five platform jobs. Record hosted results after they run. Physical-device operation, accessibility, runtime isolation and release verification remain open.

# Local verification additions

- `cargo test --locked -p localwright-core figure::tests --lib`: 8 figure tests passed, including renderer output for all ten distinct monochrome line styles and the bounded five-marker scatter selector.
- `cargo clippy --locked -p localwright-core --all-targets -- -D warnings`: passed.
- Hosted workflow verification for this feature commit is pending; no platform-specific GUI or printed output testing is claimed.
### Scientific vector PDF export

`cargo +1.88.0 test --locked -p localwright-core --features figure-pdf`: 19 unit tests and 5 doctests passed (the feature-only README sample is ignored by rustdoc); Rust 1.95 feature Clippy, default workspace check, format check, capability registry validation and `git diff --check` also passed. The standalone `scientific_pdf` example generated a PDF inspected with Poppler `pdfinfo`: one unencrypted page, 510 × 340.5 points (180 × 120 mm), PDF 1.7. `pdftoppm` rasterized the PDF for visual inspection; title, axes, legend, lines and markers rendered with two high-contrast categorical samples and marker/dash differences. `pdffonts` found no embedded fonts because labels are vector outlines. The unit test verifies no image XObject marker and no overwrite. This is local Linux visual validation, not cross-platform typography equivalence.

### Shared runtime Windows console option

The private-engine invocation contract now includes an opt-in hidden-console flag. The Localwright engine process fixture requests this flag on Windows, exercising the same bounded runtime launch path while checking normal output and exit handling. Local Linux engine tests (4) and strict Clippy pass; the five-target native workflow is required to compile and exercise the Windows branch.


## Native input-directory dialog

The File menu now includes shared asynchronous input and output folder pickers. A standalone Iced consumer demonstrates a bounded non-recursive inventory over the selected input folder; it skips symlinks and does not read file contents. Optionally, it writes a small report to the selected output directory through Localwright's no-overwrite helper. Both actions are in Localwright's command registry and their labels have English/Spanish catalog fixtures. No dependency was added. Source-level whitespace checks are pending; this workspace lacks Rust/Cargo/rustfmt, so Check and Integration must verify compilation and the GUI example.
