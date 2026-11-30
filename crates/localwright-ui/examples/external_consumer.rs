use localwright_core::{Job, Operation, Outcome, Request, Result};
fn handle(r: Request, j: Job) -> Result<Outcome> {
    j.check()?;
    Ok(Outcome {
        preview: format!("{} Unicode characters", r.parameter.chars().count()),
        ..Outcome::default()
    })
}
fn main() -> iced::Result {
    localwright_ui::run_with_saved_appearance(
        "Independent text counter",
        "localwright-text-counter",
        &[Operation {
            id: "count",
            label: "Count",
            hint: "Enter text, then use New project tab or Ctrl/Command+T to open independent workspaces. Use Ctrl/Command+W to close the active tab and Ctrl+Tab or Ctrl+Shift+Tab to switch tabs. Use Ctrl+Alt+1/2/3 on Windows/Linux or Command+Option+1/2/3 on macOS to switch Results, Draft, and the available Data table. The selected workspace tab adds a localized visible selected label. Follow system appearance updates the client-area palette automatically while enabled; choosing a theme switches back to a saved explicit theme. Enable High-contrast workbench palette to change actual widget colors while keeping your selected theme for later, or enable High-contrast focus outlines for stronger input focus. Saved appearance preferences restore tab metadata and accessibility options. Use File > Save workspace session… to explicitly save paths and drafts; Restore workspace session… appends tabs and never runs an operation automatically. Session files omit result payloads and are unencrypted.",
        }],
        handle,
    )
}
