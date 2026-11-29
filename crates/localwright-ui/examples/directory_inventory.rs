use localwright_core::{write_bytes, Error, ErrorKind, Job, Operation, Outcome, Request};
use std::path::Path;

const MAX_ENTRIES: usize = 100_000;

fn inventory(request: Request, job: Job) -> localwright_core::Result<Outcome> {
    job.check()?;
    let root = Path::new(&request.input);
    let metadata = std::fs::symlink_metadata(root)
        .map_err(|error| Error::input(format!("Could not inspect selected directory: {error}")))?;
    if !metadata.file_type().is_dir() {
        return Err(Error::input(
            "Select a directory, not a file or symbolic link",
        ));
    }

    let entries = std::fs::read_dir(root)
        .map_err(|error| Error::input(format!("Could not read selected directory: {error}")))?;
    let mut files = 0_u64;
    let mut directories = 0_u64;
    let mut ignored = 0_u64;
    for (index, entry) in entries.enumerate() {
        job.check()?;
        if index >= MAX_ENTRIES {
            return Err(Error::new(
                ErrorKind::Limit,
                format!("Selected directory exceeds the {MAX_ENTRIES} entry limit"),
            ));
        }
        let entry = entry.map_err(|error| {
            Error::input(format!("Could not inspect a directory entry: {error}"))
        })?;
        let kind = entry
            .file_type()
            .map_err(|error| Error::input(format!("Could not inspect an entry type: {error}")))?;
        if kind.is_file() {
            files += 1;
        } else if kind.is_dir() {
            directories += 1;
        } else {
            ignored += 1;
        }
        job.progress((index + 1) as u64, 0);
    }

    let written = if request.output.as_os_str().is_empty() {
        None
    } else {
        let output_directory = std::fs::symlink_metadata(&request.output).map_err(|error| {
            Error::input(format!(
                "Could not inspect selected output directory: {error}"
            ))
        })?;
        if !output_directory.file_type().is_dir() {
            return Err(Error::input(
                "Choose an output directory, not a file or symbolic link",
            ));
        }
        job.check()?;
        let report_path = request.output.join("directory-inventory.txt");
        let report = format!("files\t{files}\ndirectories\t{directories}\nignored\t{ignored}\n");
        write_bytes(&report_path, report.as_bytes())?;
        Some(report_path)
    };

    let output_note = written.as_ref().map_or_else(String::new, |path| {
        format!(" Report saved to {}.", path.display())
    });
    Ok(Outcome {
        preview: format!(
            "{files} regular files, {directories} subdirectories, and {ignored} links or other entries directly inside {}. The scan is non-recursive; file contents were not opened.{output_note}",
            root.display()
        ),
        written,
        ..Outcome::default()
    })
}

fn main() -> iced::Result {
    localwright_ui::run_with_saved_appearance(
        "Directory inventory example",
        "localwright-directory-inventory",
        &[Operation {
            id: "directory-inventory",
            label: "Inventory selected directory",
            hint: "Use File > Open input directory… to select a folder, then run. This bounded example counts direct children only and skips symbolic links without reading file contents. Optionally choose File > Choose output directory… to save a new directory-inventory.txt report; existing reports are never overwritten.",
        }],
        inventory,
    )
}
