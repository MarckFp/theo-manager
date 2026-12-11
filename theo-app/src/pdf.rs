//! Announcement PDFs drawn as pictures (D-101): their pages in the viewer and the first page as a
//! preview. hayro draws them in Rust, so it works the same everywhere, also where the browser has
//! no PDF viewer (Android's web view and Chrome on phones).

use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{render, PixmapSettings, RenderCache, RenderSettings};
use std::sync::Arc;

/// Most pages drawn: a longer document shows its first pages (Download has them all).
pub const MAX_PAGES: usize = 40;

/// Width of a page in the viewer, in pixels: sharp on a phone (about 400 points at 3x) and on a
/// computer, zoomed in too.
pub const PAGE_WIDTH: f32 = 1400.0;

/// Width of a preview (the first page in a card).
pub const PREVIEW_WIDTH: f32 = 600.0;

/// Pictures are never taller than this (a very long page is drawn smaller).
const MAX_SIDE: f32 = 6000.0;

/// Reads a PDF. None when it cannot be read (damaged, or locked with a password).
pub fn open(bytes: Vec<u8>) -> Option<Pdf> {
    Pdf::new(Arc::new(bytes)).ok()
}

/// How many pages the viewer draws.
pub fn pages_to_draw(pdf: &Pdf) -> usize {
    pdf.pages().len().min(MAX_PAGES)
}

/// Draws page `index` (from 0) about `width` pixels wide, as a PNG. None when there is no such
/// page or it cannot be drawn.
pub fn draw_page(pdf: &Pdf, index: usize, width: f32) -> Option<Vec<u8>> {
    let page = pdf.pages().get(index)?;
    let (w, h) = page.render_dimensions();
    if w < 1.0 || h < 1.0 {
        return None;
    }
    let scale = (width / w).min(MAX_SIDE / h).min(MAX_SIDE / w);
    let cache = RenderCache::new();
    let settings = PixmapSettings { x_scale: scale, y_scale: scale, bg_color: WHITE };
    render(page, &cache, &InterpreterSettings::default(), &RenderSettings::default(), &settings).into_png().ok()
}

/// The first page of a PDF as a PNG preview.
pub fn preview(bytes: Vec<u8>) -> Option<Vec<u8>> {
    draw_page(&open(bytes)?, 0, PREVIEW_WIDTH)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A one-page PDF with a black square (made by hand: the smallest valid file).
    fn square_pdf() -> Vec<u8> {
        let objects = [
            "<< /Type /Catalog /Pages 2 0 R >>",
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] /Contents 4 0 R >>",
        ];
        let stream = "0 0 0 rg 10 10 50 50 re f";
        let mut out = String::from("%PDF-1.4\n");
        let mut offsets = Vec::new();
        for (i, o) in objects.iter().enumerate() {
            offsets.push(out.len());
            out.push_str(&format!("{} 0 obj\n{o}\nendobj\n", i + 1));
        }
        offsets.push(out.len());
        out.push_str(&format!("4 0 obj\n<< /Length {} >>\nstream\n{stream}\nendstream\nendobj\n", stream.len()));
        let xref = out.len();
        out.push_str("xref\n0 5\n0000000000 65535 f \n");
        for o in offsets {
            out.push_str(&format!("{o:010} 00000 n \n"));
        }
        out.push_str(&format!("trailer\n<< /Size 5 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n"));
        out.into_bytes()
    }

    #[test]
    fn a_pdf_page_is_drawn_as_a_picture() {
        let Some(pdf) = open(square_pdf()) else { panic!("the PDF was not read") };
        assert_eq!(pages_to_draw(&pdf), 1);
        let Some(png) = draw_page(&pdf, 0, 400.0) else { panic!("the page was not drawn") };
        assert!(png.starts_with(b"\x89PNG"));
        assert!(draw_page(&pdf, 1, 400.0).is_none());
        assert!(preview(square_pdf()).is_some());
        assert!(open(b"not a pdf".to_vec()).is_none());
    }
}
