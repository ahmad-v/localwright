//! Small built-in interface catalogs for applications embedding the workbench.
//!
//! Applications can use these catalogs directly or provide their own translated
//! operation labels. Unknown messages deliberately fall back to the source text.

use std::borrow::Cow;

/// A built-in workbench language.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    /// English source strings.
    #[default]
    English,
    /// Spanish workbench strings.
    Spanish,
    /// French workbench strings.
    French,
    /// German workbench strings.
    German,
}

impl Language {
    /// Stable identifier written to user preferences.
    pub const fn id(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Spanish => "es",
            Self::French => "fr",
            Self::German => "de",
        }
    }

    /// Human-readable name used by the native language selector.
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Spanish => "Español",
            Self::French => "Français",
            Self::German => "Deutsch",
        }
    }

    /// Parse a supported BCP 47 language tag. This catalog supports the `en`,
    /// `es`, `fr`, and `de` primary languages with optional 2–8 ASCII
    /// alphanumeric subtags; regional variants use the base language (for
    /// example, `es-MX`).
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
            "fr" => Some(Self::French),
            "de" => Some(Self::German),
            _ => None,
        }
    }
}

/// Translate a workbench label, returning `source` when no translation exists.
pub fn translate(language: Language, source: &'static str) -> &'static str {
    match language {
        Language::English => source,
        Language::Spanish => match source {
            "File" => "Archivo", "Edit" => "Editar", "View" => "Ver", "Tools" => "Herramientas",
            "Help" => "Ayuda", "Projects" => "Proyectos", "Operation" => "Operación", "Workspace navigation" => "Navegación del espacio de trabajo", "Theme" => "Tema",
            "UI scale (%)" => "Escala de interfaz (%)", "Language" => "Idioma", "Show toolbar" => "Mostrar barra de herramientas",
            "High-contrast focus outlines" => "Contornos de foco de alto contraste", "High-contrast workbench palette" => "Paleta de alto contraste del espacio de trabajo",
            "Follow system appearance (updates automatically)" => "Seguir la apariencia del sistema (actualización automática)",
            "Input path" => "Ruta de entrada", "New output path" => "Nueva ruta de salida", "Operation parameter" => "Parámetro de operación",
            "Run shortcut" => "Atajo para ejecutar", "Cancel shortcut" => "Atajo para cancelar", "Narrow controls shortcut" => "Atajo para reducir controles",
            "Widen controls shortcut" => "Atajo para ampliar controles", "New project shortcut" => "Atajo para nuevo proyecto", "Close project shortcut" => "Atajo para cerrar proyecto",
            "Result and warnings" => "Resultado y advertencias", "Editable draft / transcript" => "Borrador / transcripción", "Rows per page" => "Filas por página",
            "Filter loaded table rows" => "Filtrar filas cargadas", "Schema and column metadata" => "Esquema y metadatos de columnas",
            "No typed table is available for this result." => "Este resultado no contiene una tabla tipada.",
            "Load a supported table and run the Inspect typed table operation." => "Cargue una tabla compatible y ejecute Inspeccionar tabla tipada.",
            "Ready" => "Listo", "Run" => "Ejecutar", "Cancel" => "Cancelar", "Browse" => "Examinar", "Browse…" => "Examinar…",
            "Save as" => "Guardar como", "Open input…" => "Abrir entrada…", "Open input directory…" => "Abrir directorio de entrada…",
            "Choose output directory…" => "Elegir directorio de salida…", "Save as…" => "Guardar como…", "New project tab" => "Nueva pestaña de proyecto",
            "Close project tab" => "Cerrar pestaña de proyecto", "selected" => "seleccionado", "of" => "de", "Path to local input" => "Ruta del archivo de entrada",
            "Output path" => "Ruta del archivo de salida", "See operation description" => "Consulte la descripción de la operación", "Data table" => "Tabla de datos",
            "First" => "Primera", "Previous" => "Anterior", "Next" => "Siguiente", "Last" => "Última", "Search values in the loaded table" => "Buscar valores en la tabla cargada",
            "Rows" => "Filas", "rows match the loaded page filter" => "filas coinciden con el filtro de la página cargada", "Row" => "Fila", "Page" => "Página",
            "Previous page" => "Página anterior", "Next page" => "Página siguiente", "Select row" => "Seleccionar fila", "Save workspace session…" => "Guardar sesión del espacio…",
            "Restore workspace session…" => "Restaurar sesión del espacio…", "Run operation" => "Ejecutar operación", "Cancel operation" => "Cancelar operación",
            "Results" => "Resultados", "Draft / transcript" => "Borrador / transcripción", "Keyboard shortcuts" => "Atajos de teclado", "Toggle toolbar" => "Mostrar u ocultar barra",
            _ => source,
        },
        Language::French => match source {
            "File" => "Fichier", "Edit" => "Édition", "View" => "Affichage", "Tools" => "Outils", "Help" => "Aide",
            "Projects" => "Projets", "Operation" => "Opération", "Workspace navigation" => "Navigation de l’espace de travail", "Theme" => "Thème", "UI scale (%)" => "Échelle de l’interface (%)",
            "Language" => "Langue", "Show toolbar" => "Afficher la barre d’outils", "High-contrast focus outlines" => "Contours de focus à contraste élevé",
            "High-contrast workbench palette" => "Palette de l’espace de travail à contraste élevé", "Follow system appearance (updates automatically)" => "Suivre l’apparence du système (mise à jour automatique)",
            "Input path" => "Chemin d’entrée", "New output path" => "Nouveau chemin de sortie", "Operation parameter" => "Paramètre de l’opération",
            "Run shortcut" => "Raccourci d’exécution", "Cancel shortcut" => "Raccourci d’annulation", "Narrow controls shortcut" => "Raccourci pour réduire les commandes",
            "Widen controls shortcut" => "Raccourci pour élargir les commandes", "New project shortcut" => "Raccourci pour créer un projet", "Close project shortcut" => "Raccourci pour fermer le projet",
            "Result and warnings" => "Résultat et avertissements", "Editable draft / transcript" => "Brouillon / transcription modifiable", "Rows per page" => "Lignes par page",
            "Filter loaded table rows" => "Filtrer les lignes chargées", "Schema and column metadata" => "Schéma et métadonnées des colonnes",
            "No typed table is available for this result." => "Aucun tableau typé n’est disponible pour ce résultat.",
            "Load a supported table and run the Inspect typed table operation." => "Chargez un tableau pris en charge et lancez l’inspection du tableau typé.",
            "Ready" => "Prêt", "Run" => "Exécuter", "Cancel" => "Annuler", "Browse" => "Parcourir", "Browse…" => "Parcourir…",
            "Save as" => "Enregistrer sous", "Open input…" => "Ouvrir l’entrée…", "Open input directory…" => "Ouvrir le dossier d’entrée…",
            "Choose output directory…" => "Choisir le dossier de sortie…", "Save as…" => "Enregistrer sous…", "New project tab" => "Nouvel onglet de projet",
            "Close project tab" => "Fermer l’onglet de projet", "selected" => "sélectionné", "of" => "sur", "Path to local input" => "Chemin du fichier d’entrée",
            "Output path" => "Chemin de sortie", "See operation description" => "Consulter la description de l’opération", "Data table" => "Tableau de données",
            "First" => "Première", "Previous" => "Précédent", "Next" => "Suivant", "Last" => "Dernière", "Search values in the loaded table" => "Rechercher dans le tableau chargé",
            "Rows" => "Lignes", "rows match the loaded page filter" => "lignes correspondent au filtre de la page chargée", "Row" => "Ligne", "Page" => "Page",
            "Previous page" => "Page précédente", "Next page" => "Page suivante", "Select row" => "Sélectionner la ligne", "Save workspace session…" => "Enregistrer la session…",
            "Restore workspace session…" => "Restaurer la session…", "Run operation" => "Exécuter l’opération", "Cancel operation" => "Annuler l’opération",
            "Results" => "Résultats", "Draft / transcript" => "Brouillon / transcription", "Keyboard shortcuts" => "Raccourcis clavier", "Toggle toolbar" => "Afficher ou masquer la barre d’outils",
            _ => source,
        },
        Language::German => match source {
            "File" => "Datei", "Edit" => "Bearbeiten", "View" => "Ansicht", "Tools" => "Werkzeuge", "Help" => "Hilfe",
            "Projects" => "Projekte", "Operation" => "Vorgang", "Workspace navigation" => "Arbeitsbereich-Navigation", "Theme" => "Design", "UI scale (%)" => "Oberflächenskalierung (%)",
            "Language" => "Sprache", "Show toolbar" => "Werkzeugleiste anzeigen", "High-contrast focus outlines" => "Fokusränder mit hohem Kontrast",
            "High-contrast workbench palette" => "Arbeitsbereich-Palette mit hohem Kontrast", "Follow system appearance (updates automatically)" => "Systemdarstellung folgen (automatische Aktualisierung)",
            "Input path" => "Eingabepfad", "New output path" => "Neuer Ausgabepfad", "Operation parameter" => "Vorgangsparameter",
            "Run shortcut" => "Tastenkürzel zum Ausführen", "Cancel shortcut" => "Tastenkürzel zum Abbrechen", "Narrow controls shortcut" => "Tastenkürzel zum Verkleinern der Steuerung",
            "Widen controls shortcut" => "Tastenkürzel zum Vergrößern der Steuerung", "New project shortcut" => "Tastenkürzel für neues Projekt", "Close project shortcut" => "Tastenkürzel zum Schließen des Projekts",
            "Result and warnings" => "Ergebnis und Warnungen", "Editable draft / transcript" => "Bearbeitbarer Entwurf / Transkript", "Rows per page" => "Zeilen pro Seite",
            "Filter loaded table rows" => "Geladene Tabellenzeilen filtern", "Schema and column metadata" => "Schema und Spaltenmetadaten",
            "No typed table is available for this result." => "Für dieses Ergebnis ist keine typisierte Tabelle verfügbar.",
            "Load a supported table and run the Inspect typed table operation." => "Laden Sie eine unterstützte Tabelle und führen Sie die Prüfung der typisierten Tabelle aus.",
            "Ready" => "Bereit", "Run" => "Ausführen", "Cancel" => "Abbrechen", "Browse" => "Durchsuchen", "Browse…" => "Durchsuchen…",
            "Save as" => "Speichern unter", "Open input…" => "Eingabe öffnen…", "Open input directory…" => "Eingabeordner öffnen…",
            "Choose output directory…" => "Ausgabeordner auswählen…", "Save as…" => "Speichern unter…", "New project tab" => "Neuer Projekt-Tab",
            "Close project tab" => "Projekt-Tab schließen", "selected" => "ausgewählt", "of" => "von", "Path to local input" => "Pfad zur lokalen Eingabe",
            "Output path" => "Ausgabepfad", "See operation description" => "Vorgangsbeschreibung ansehen", "Data table" => "Datentabelle",
            "First" => "Erste", "Previous" => "Zurück", "Next" => "Weiter", "Last" => "Letzte", "Search values in the loaded table" => "Werte in der geladenen Tabelle suchen",
            "Rows" => "Zeilen", "rows match the loaded page filter" => "Zeilen entsprechen dem Filter der geladenen Seite", "Row" => "Zeile", "Page" => "Seite",
            "Previous page" => "Vorherige Seite", "Next page" => "Nächste Seite", "Select row" => "Zeile auswählen", "Save workspace session…" => "Arbeitsbereich-Sitzung speichern…",
            "Restore workspace session…" => "Arbeitsbereich-Sitzung wiederherstellen…", "Run operation" => "Vorgang ausführen", "Cancel operation" => "Vorgang abbrechen",
            "Results" => "Ergebnisse", "Draft / transcript" => "Entwurf / Transkript", "Keyboard shortcuts" => "Tastenkürzel", "Toggle toolbar" => "Werkzeugleiste ein- oder ausblenden",
            _ => source,
        },
    }
}

/// Translate a runtime message or return it unchanged when it is not in the
/// built-in catalog. This is useful for status text assembled at runtime; apps
/// can pass dynamic strings without leaking them or forcing them to be `'static`.
///
/// The built-in catalogs intentionally cover Localwright-owned messages. An
/// embedding application's operation labels remain its responsibility.
pub fn translate_text<'a>(language: Language, source: &'a str) -> Cow<'a, str> {
    let translated = match language {
        Language::English => None,
        Language::Spanish => match source {
            "Ready" => Some("Listo"),
            "Running operation" => Some("Ejecutando operación"),
            "Cancellation requested; waiting for operation" => {
                Some("Cancelación solicitada; esperando a que termine la operación")
            }
            "Finished" => Some("Terminado"),
            "Table workspace unavailable" => Some("Espacio de tabla no disponible"),
            "High-contrast focus outlines enabled" => {
                Some("Contornos de foco de alto contraste activados")
            }
            "High-contrast focus outlines disabled" => {
                Some("Contornos de foco de alto contraste desactivados")
            }
            "High-contrast workbench palette enabled" => Some("Paleta de alto contraste activada"),
            "High-contrast workbench palette disabled" => {
                Some("Paleta de alto contraste desactivada")
            }
            _ => None,
        },
        Language::French => match source {
            "Ready" => Some("Prêt"),
            "Running operation" => Some("Exécution de l’opération"),
            "Cancellation requested; waiting for operation" => {
                Some("Annulation demandée ; attente de la fin de l’opération")
            }
            "Finished" => Some("Terminé"),
            "Table workspace unavailable" => Some("Espace de tableau indisponible"),
            "High-contrast focus outlines enabled" => {
                Some("Contours de focus à contraste élevé activés")
            }
            "High-contrast focus outlines disabled" => {
                Some("Contours de focus à contraste élevé désactivés")
            }
            "High-contrast workbench palette enabled" => Some("Palette à contraste élevé activée"),
            "High-contrast workbench palette disabled" => {
                Some("Palette à contraste élevé désactivée")
            }
            _ => None,
        },
        Language::German => match source {
            "Ready" => Some("Bereit"),
            "Running operation" => Some("Vorgang wird ausgeführt"),
            "Cancellation requested; waiting for operation" => {
                Some("Abbruch angefordert; Vorgang wird beendet")
            }
            "Finished" => Some("Abgeschlossen"),
            "Table workspace unavailable" => Some("Tabellenarbeitsbereich nicht verfügbar"),
            "High-contrast focus outlines enabled" => {
                Some("Fokusränder mit hohem Kontrast aktiviert")
            }
            "High-contrast focus outlines disabled" => {
                Some("Fokusränder mit hohem Kontrast deaktiviert")
            }
            "High-contrast workbench palette enabled" => {
                Some("Arbeitsbereich-Palette mit hohem Kontrast aktiviert")
            }
            "High-contrast workbench palette disabled" => {
                Some("Arbeitsbereich-Palette mit hohem Kontrast deaktiviert")
            }
            _ => None,
        },
    };
    translated.map_or_else(|| Cow::Borrowed(source), Cow::Borrowed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_supported_language_and_regional_fallbacks() {
        assert_eq!(Language::parse("en"), Some(Language::English));
        assert_eq!(Language::parse("es-MX"), Some(Language::Spanish));
        assert_eq!(Language::parse("ES_mx"), Some(Language::Spanish));
        assert_eq!(Language::parse("fr-CA"), Some(Language::French));
        assert_eq!(Language::parse("de-DE"), Some(Language::German));
        assert_eq!(Language::parse("es--MX"), None);
        assert_eq!(Language::parse("-es"), None);
        assert_eq!(Language::parse("es-"), None);
        assert_eq!(Language::parse("es-💫"), None);
        assert_eq!(Language::parse("it"), None);
        assert_eq!(Language::parse(""), None);
    }

    #[test]
    fn unknown_messages_fall_back_to_source() {
        assert_eq!(
            translate(Language::Spanish, "custom operation"),
            "custom operation"
        );
        assert_eq!(translate(Language::Spanish, "Run"), "Ejecutar");
        assert_eq!(translate(Language::French, "Run"), "Exécuter");
        assert_eq!(translate(Language::German, "Run"), "Ausführen");
        assert_eq!(translate(Language::English, "Run"), "Run");
    }

    #[test]
    fn runtime_messages_are_localized_without_losing_dynamic_fallbacks() {
        for (language, expected) in [
            (Language::Spanish, "Ejecutando operación"),
            (Language::French, "Exécution de l’opération"),
            (Language::German, "Vorgang wird ausgeführt"),
        ] {
            assert_eq!(translate_text(language, "Running operation"), expected);
        }

        let dynamic = format!("A consumer-specific result: {}", 42);
        assert_eq!(translate_text(Language::French, &dynamic), dynamic);
        assert_eq!(
            translate_text(Language::English, "Running operation"),
            "Running operation"
        );
    }

    #[test]
    fn localizes_shared_workbench_controls_in_all_built_in_languages() {
        for (language, expected) in [
            (Language::Spanish, "Tabla de datos"),
            (Language::French, "Tableau de données"),
            (Language::German, "Datentabelle"),
        ] {
            assert_eq!(translate(language, "Data table"), expected);
            assert_ne!(language.display_name(), "English");
            assert_eq!(Language::parse(language.id()), Some(language));
        }
        assert_eq!(
            translate(Language::French, "application label"),
            "application label"
        );
        assert_eq!(
            translate(Language::German, "application label"),
            "application label"
        );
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
