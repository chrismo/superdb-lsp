use serde::Deserialize;

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Options {
    pub tab_size: usize,
    pub insert_spaces: bool,
    trim_trailing_whitespace: bool,
    insert_final_newline: bool,
    trim_final_newlines: bool,
}

impl Options {
    pub fn finish(&self, mut out: String) -> String {
        if self.trim_trailing_whitespace {
            let lines: Vec<&str> = out
                .split('\n')
                .map(|l| l.trim_end_matches([' ', '\t']))
                .collect();
            out = lines.join("\n");
        }
        if self.trim_final_newlines {
            out.truncate(out.trim_end_matches('\n').len());
        }
        if self.insert_final_newline && !out.ends_with('\n') {
            out.push('\n');
        }
        out
    }
}
