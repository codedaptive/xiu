// Rename's plan over many files: every file rewritten, or the whole plan refused.
use crate::file_places::FilePlaces;
use crate::file_rewrite::FileRewrite;
use crate::plan_refusal::PlanRefusal;
use crate::rewrite_file::rewrite_file;

/// Plans all or refuses all (docs/spec/CHARTER-xiu.md, always-true 2): each file's rewrite, in input order, or the
/// first file's refusal, naming its path, with no rewrite returned.
pub fn rewrite_plan(files: &[FilePlaces], old_name: &str, new_name: &str) -> Result<Vec<FileRewrite>, PlanRefusal> {
    files
        .iter()
        .map(|file| {
            rewrite_file(&file.content, old_name, new_name, &file.places)
                .map_err(|refusal| PlanRefusal { path: file.path.clone(), refusal })
        })
        .collect()
}
