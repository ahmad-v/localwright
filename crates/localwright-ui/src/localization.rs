//! Small built-in interface catalogs for applications embedding the workbench.
//!
//! Applications can use these catalogs directly or provide their own translated
//! operation labels. Unknown messages deliberately fall back to the source text.

/// A built-in workbench language.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    /// English source strings.
    #[default]
    English,
    /// Spanish workbench strings.
    Spanish,
}

impl Language {
    /// Stable identifier written to user preferences.
    pub const fn id(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Spanish => "es",
        }
    }

    /// Parse a supported BCP 47 language tag. This catalog supports the `en`
    /// and `es` primary languages with optional 2–8 ASCII alphanumeric subtags;
    /// regional variants use the base language (for example, `es-MX`).
    pub fn parse(value: &str) -> Option<Self> {
        if value.is_empty() || value.len() > 63 || !value.is_ascii() {
            return None;
        }
        let normalized = value.replace('_', "-");
        let mut segments = normalized.split('-');
        let primary = segments.next()?;
        if !(2..=3).contains(&primary.len())
            || !primary.bytes().all(|byte| byte.is_ascii_alphabetic())
        {
            return None;
        }
        if segments.any(|segment| {
            !(2..=8).contains(&segment.len())
                || !segment.bytes().all(|byte| byte.is_ascii_alphanumeric())
        }) {
            return None;
        }
        match primary.to_ascii_lowercase().as_str() {
            "en" => Some(Self::English),
            "es" => Some(Self::Spanish),
            _ => None,
        }
    }
}

/// Translate a workbench label, returning `source` when no translation exists.
pub fn translate(language: Language, source: &'static str) -> &'static str {
    if language == Language::English {
        return source;
    }
    match source {
        "File" => "Archivo",
        "Edit" => "Editar",
        "View" => "Ver",
        "Tools" => "Herramientas",
        "Help" => "Ayuda",
        "Projects" => "Proyectos",
        "Operation" => "Operación",
        "Theme" => "Tema",
        "UI scale (%)" => "Escala de interfaz (%)",
        "Language" => "Idioma",
        "Show toolbar" => "Mostrar barra de herramientas",
        "High-contrast focus outlines" => "Contornos de foco de alto contraste",
        "High-contrast workbench palette" => "Paleta de alto contraste del espacio de trabajo",
        "Follow system appearance (updates automatically)" => {
            "Seguir la apariencia del sistema (actualización automática)"
        }
        "Input path" => "Ruta de entrada",
        "New output path" => "Nueva ruta de salida",
        "Operation parameter" => "Parámetro de operación",
        "Run shortcut" => "Atajo para ejecutar",
        "Cancel shortcut" => "Atajo para cancelar",
        "Narrow controls shortcut" => "Atajo para reducir controles",
        "Widen controls shortcut" => "Atajo para ampliar controles",
        "New project shortcut" => "Atajo para nuevo proyecto",
        "Close project shortcut" => "Atajo para cerrar proyecto",
        "Result and warnings" => "Resultado y advertencias",
        "Editable draft / transcript" => "Borrador / transcripción editable",
        "Rows per page" => "Filas por página",
        "Filter loaded table rows" => "Filtrar filas cargadas",
        "Schema and column metadata" => "Esquema y metadatos de columnas",
        "No typed table is available for this result." => {
            "Este resultado no contiene una tabla tipada."
        }
        "Load a supported table and run the Inspect typed table operation." => {
            "Cargue una tabla compatible y ejecute Inspeccionar tabla tipada."
        }
        "Ready" => "Listo",
        "Run" => "Ejecutar",
        "Cancel" => "Cancelar",
        "Browse" => "Examinar",
        "Browse…" => "Examinar…",
        "Save as" => "Guardar como",
        "Open input…" => "Abrir entrada…",
        "Open input directory…" => "Abrir directorio de entrada…",
        "Choose output directory…" => "Elegir directorio de salida…",
        "Save as…" => "Guardar como…",
        "New project tab" => "Nueva pestaña de proyecto",
        "Close project tab" => "Cerrar pestaña de proyecto",
        "selected" => "seleccionado",
        "of" => "de",
        "Path to local input" => "Ruta del archivo de entrada",
        "Output path" => "Ruta del archivo de salida",
        "See operation description" => "Consulte la descripción de la operación",
        "Data table" => "Tabla de datos",
        "First" => "Primera",
        "Previous" => "Anterior",
        "Next" => "Siguiente",
        "Last" => "Última",
        "Search values in the loaded table" => "Buscar valores en la tabla cargada",
        "Rows" => "Filas",
        "rows match the loaded page filter" => "filas coinciden con el filtro de la página cargada",
        "Row" => "Fila",
        "Page" => "Página",
        "Previous page" => "Página anterior",
        "Next page" => "Página siguiente",
        "Select row" => "Seleccionar fila",
        "Save workspace session…" => "Guardar sesión del espacio…",
        "Restore workspace session…" => "Restaurar sesión del espacio…",
        "Run operation" => "Ejecutar operación",
        "Cancel operation" => "Cancelar operación",
        "Results" => "Resultados",
        "Draft / transcript" => "Borrador / transcripción",
        "Keyboard shortcuts" => "Atajos de teclado",
        "Toggle toolbar" => "Mostrar u ocultar barra",
        _ => source,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_supported_language_and_regional_fallbacks() {
        assert_eq!(Language::parse("en"), Some(Language::English));
        assert_eq!(Language::parse("es-MX"), Some(Language::Spanish));
        assert_eq!(Language::parse("ES_mx"), Some(Language::Spanish));
        assert_eq!(Language::parse("es--MX"), None);
        assert_eq!(Language::parse("-es"), None);
        assert_eq!(Language::parse("es-"), None);
        assert_eq!(Language::parse("es-💫"), None);
        assert_eq!(Language::parse("fr"), None);
        assert_eq!(Language::parse(""), None);
    }

    #[test]
    fn unknown_messages_fall_back_to_source() {
        assert_eq!(
            translate(Language::Spanish, "custom operation"),
            "custom operation"
        );
        assert_eq!(translate(Language::Spanish, "Run"), "Ejecutar");
        assert_eq!(translate(Language::English, "Run"), "Run");
    }

    #[test]
    fn localizes_table_and_file_controls_without_translating_data() {
        for (source, expected) in [
            ("Open input directory…", "Abrir directorio de entrada…"),
            ("Choose output directory…", "Elegir directorio de salida…"),
            ("Browse…", "Examinar…"),
            ("Save as…", "Guardar como…"),
            ("Path to local input", "Ruta del archivo de entrada"),
            ("Output path", "Ruta del archivo de salida"),
            ("Previous page", "Página anterior"),
            ("Next page", "Página siguiente"),
            ("Rows", "Filas"),
            ("Select row", "Seleccionar fila"),
            ("Data table", "Tabla de datos"),
            (
                "High-contrast workbench palette",
                "Paleta de alto contraste del espacio de trabajo",
            ),
            (
                "Follow system appearance (updates automatically)",
                "Seguir la apariencia del sistema (actualización automática)",
            ),
        ] {
            assert_eq!(translate(Language::Spanish, source), expected);
        }
        assert_eq!(
            translate(Language::Spanish, "experiment label"),
            "experiment label"
        );
    }
}
