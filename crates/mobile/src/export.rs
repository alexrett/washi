//! Export a note to PDF, Word or HTML, into a temporary file the share
//! sheet hands to other apps (Files, Mail, Print…).

use std::path::PathBuf;

use gpui_kit::*;

use crate::note::Note;
use crate::settings::Prefs;

#[derive(Clone, Copy)]
pub enum Format {
    Pdf,
    Docx,
    Html,
}

impl Format {
    fn extension(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Docx => "docx",
            Self::Html => "html",
        }
    }
}

/// Everything an export needs, taken on the main thread; `run` works off it.
pub struct Job {
    markdown: String,
    options: note_export::Options,
    format: Format,
}

impl Job {
    pub fn new(note: &Entity<Note>, format: Format, cx: &App) -> Self {
        let n = note.read(cx);
        let settings = Prefs::settings(cx);
        let options = note_export::Options {
            base_dir: n.dir(),
            title: n.title(),
            font_family: settings.font_family.clone(),
            mono_font_family: settings.mono_font_family.clone(),
            slides: settings.slides.clone(),
        };
        let text = note_core::links::expand_wiki_links(&n.file_text(cx));
        let markdown = note_core::scripts::expand(&text, settings.superscript, settings.subscript);
        Self { markdown, options, format }
    }

    /// The Markdown the export is made of.
    pub fn markdown(&self) -> &str {
        &self.markdown
    }

    /// The PDF's first `max` pages as GPUI images, `width_px` wide, and how
    /// many pages there are in all.
    pub fn pages(&self, width_px: u32, max: usize) -> Result<(Vec<std::sync::Arc<RenderImage>>, usize), String> {
        let pages = note_export::pdf::layout(&self.markdown, &self.options)?;
        let images = (0..pages.len().min(max))
            .filter_map(|i| pages.render(i, width_px))
            .map(|mut rgba| {
                // GPUI wants BGRA.
                for pixel in rgba.as_chunks_mut::<4>().0 {
                    pixel.swap(0, 2);
                }
                std::sync::Arc::new(RenderImage::new(vec![image::Frame::new(rgba)]))
            })
            .collect();
        Ok((images, pages.len()))
    }

    /// Write the export to a temporary folder; returns the file.
    pub fn run(self) -> Result<PathBuf, String> {
        let bytes = match self.format {
            Format::Html => note_export::to_html(&self.markdown, &self.options).into_bytes(),
            Format::Docx => note_export::to_docx(&self.markdown, &self.options)?,
            Format::Pdf => note_export::to_pdf(&self.markdown, &self.options)?,
        };
        let dir = std::env::temp_dir().join("Export");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let name: String = self.options.title.chars().map(|c| if matches!(c, '/' | ':') { '-' } else { c }).collect();
        let path = dir.join(format!("{name}.{}", self.format.extension()));
        note_core::fsio::write_atomic(&path, &bytes).map_err(|e| e.to_string())?;
        Ok(path)
    }
}
