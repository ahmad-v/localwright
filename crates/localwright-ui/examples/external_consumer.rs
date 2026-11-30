use localwright_core::{Job, Operation, Outcome, Request, Result};

fn translate_operation(language: localwright_ui::Language, source: &'static str) -> &'static str {
    use localwright_ui::Language;
    match (language, source) {
        (Language::Spanish, "Count") => "Contar",
        (Language::Spanish, "Count characters in the draft.") => "Contar caracteres del borrador.",
        (Language::French, "Count") => "Compter",
        (Language::French, "Count characters in the draft.") => {
            "Compter les caractères du brouillon."
        }
        (Language::German, "Count") => "Zählen",
        (Language::German, "Count characters in the draft.") => "Zeichen im Entwurf zählen.",
        _ => source,
    }
}

fn handle(r: Request, j: Job) -> Result<Outcome> {
    j.check()?;
    Ok(Outcome {
        preview: format!("{} Unicode characters", r.parameter.chars().count()),
        ..Outcome::default()
    })
}
fn main() -> iced::Result {
    localwright_ui::run_with_localized_operations(
        "Independent text counter",
        "localwright-text-counter",
        &[Operation {
            id: "count",
            label: "Count",
            hint: "Count characters in the draft.",
        }],
        handle,
        translate_operation,
    )
}
