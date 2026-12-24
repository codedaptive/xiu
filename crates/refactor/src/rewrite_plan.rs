use crate::file_places::FilePlaces;
use crate::file_rewrite::FileRewrite;
use crate::plan_refusal::PlanRefusal;
use crate::rewrite_file::rewrite_file;

pub fn rewrite_plan(files: &[FilePlaces], old_name: &str, new_name: &str) -> Result<Vec<FileRewrite>, PlanRefusal> {
    files
        .iter()
        .map(|file| {
            rewrite_file(&file.content, old_name, new_name, &file.places, &file.language)
                .map_err(|refusal| PlanRefusal { path: file.path.clone(), refusal })
        })
        .collect()
}
