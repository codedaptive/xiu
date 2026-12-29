use super::emitted::emitted;
use super::ts_extension::Extension;
use super::ts_style::Style;

impl Style {
    pub(super) fn extension<'a>(&self, mode: &str, file: &'a str) -> Result<&'a str, String> {
        let js = emitted(file).ok_or_else(|| format!("unsupported target {file}"))?;
        if matches!(mode, "node16" | "node18" | "node20" | "nodenext") {
            return Ok(js);
        }
        if self.extensions.len() > 1 {
            return Err("ambiguous relative import extensions".into());
        }
        match self.extensions.first() {
            Some(Extension::Emitted) => Ok(js),
            Some(Extension::Source) => file.rfind('.').map(|at| &file[at..]).ok_or("missing extension".into()),
            _ => Ok(""),
        }
    }
}
