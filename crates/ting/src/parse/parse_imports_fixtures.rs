use crate::file_hash::FileHash;
use crate::file_imports::FileImports;
use crate::import_line::ImportLine;
use crate::imports_answer::ImportsAnswer;

pub(super) const H: &str = "a4d24cfe58a49216a54e47fec5242b285009f766d16a9713478d4beacf411b81";

pub(super) fn line(line: u32, text: &str, names: &[&str], from: Option<&str>) -> ImportLine {
    ImportLine {
        line,
        text: text.to_string(),
        names: names.iter().map(|name| name.to_string()).collect(),
        from: from.map(str::to_string),
    }
}

pub(super) fn found(file: &str, hash: Option<&str>, imports: Vec<ImportLine>, not_indexed: Option<&str>, files: Option<Vec<FileHash>>) -> ImportsAnswer {
    ImportsAnswer::Found(FileImports {
        file: file.to_string(),
        hash: hash.map(str::to_string),
        imports,
        not_indexed: not_indexed.map(str::to_string),
        files,
    })
}
