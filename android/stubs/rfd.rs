//! Android: `rfd`'s file dialogs, as the system picker (Storage Access Framework, through
//! android/bridge.rs). Picked files are copied into the app's cache, since the app reads
//! them by path; a picked folder is its path on the storage it's on.

use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct FileDialog {
    mime_types: Vec<&'static str>,
}

/// The MIME type an extension filter stands for, coarsely: the picker filters by type.
fn mime_type(extension: &str) -> &'static str {
    match extension.to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" | "png" | "webp" | "gif" => "image/*",
        "mp3" | "m4a" | "aac" | "flac" | "ogg" | "opus" | "wav" | "wma" | "alac" => "audio/*",
        _ => "*/*",
    }
}

impl FileDialog {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn set_title(self, _title: impl Into<String>) -> Self {
        self
    }
    pub fn add_filter(mut self, _name: impl Into<String>, extensions: &[impl ToString]) -> Self {
        for e in extensions {
            let m = mime_type(&e.to_string());
            if !self.mime_types.contains(&m) {
                self.mime_types.push(m);
            }
        }
        self
    }
    /// The picker starts where it last was; Android doesn't take a path.
    pub fn set_directory<P: AsRef<Path>>(self, _path: P) -> Self {
        self
    }
    fn types(&self) -> Vec<&'static str> {
        if self.mime_types.contains(&"*/*") { Vec::new() } else { self.mime_types.clone() }
    }
    pub fn pick_file(self) -> Option<PathBuf> {
        crate::android::bridge::pick(0, &self.types())?.into_iter().next()
    }
    pub fn pick_files(self) -> Option<Vec<PathBuf>> {
        crate::android::bridge::pick(1, &self.types())
    }
    pub fn pick_folder(self) -> Option<PathBuf> {
        crate::android::bridge::pick(2, &[])?.into_iter().next()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn extensions_map_to_picker_types() {
        assert_eq!(super::mime_type("JPG"), "image/*");
        assert_eq!(super::mime_type("flac"), "audio/*");
        assert_eq!(super::mime_type("pdf"), "*/*");
    }
}
