# Offline manual | Localwright

Development source only. Launch the GUI after compiling. Choose an operation, enter local input path and a new output path where needed, set the parameter as described under the operation selector, then Run. Status and errors are shown below. Cancel requests cooperative cancellation. The draft editor accepts transcript or plain text. Structured result reports with bounded string `headers` and row-array `preview` fields render in a scrollable table with row indices; other results remain plain text. Native asynchronous open/save dialogs, workspace tabs, persisted resizing, and an opt-in high-contrast focus outline for editable inputs are integrated. Full keyboard focus management and screen-reader verification remain pending.

- `settings`: JSON settings parse/save-new.
- `jobs`: Single background job and cooperative cancellation.
- `themes`: 20 client-area color presets.
- `figures`: Labeled multi-series SVG line/scatter exports, licensed scientific palettes, marker/dash styles, reproducible linear or log10 axis scales, bounded tick counts, fixed/scientific tick formatting, units in axis labels, and optional legends. Configured SVG and optional physical-dimension vector PDF exports use the same renderer. The PDF font still comes from the host system.
- `external-consumer`: Independent character-count GUI example.

Limitations: Configured multi-series axes and SVG/PDF exports passed Check and Integration plus all five native targets on `296295a4f44ea7b629ac475e6155dc4756982a7c`; vector output tests check PDF structure and physical page metadata. A separate visual spot-check has not been performed. Logarithmic axes accept only strictly positive values; custom tick locations and colorbars are not provided by this API. Only two crates; jobs are cooperative, not hard timeout or process isolation. Theme presets primarily customize client colors; system theme detection, persistent project tabs, icons, localization and complete accessibility remain open. Private engine discovery and process lifecycle hygiene are available, but do not constitute a security sandbox.

No output overwrite is allowed. No accounts, ads, telemetry or runtime downloads are intended. Do not use this unverified snapshot with valuable or hostile input. Citation and donations are voluntary.
