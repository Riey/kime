//! The hanja candidate list, drawn by kime-wayland itself as an
//! `zwp_input_popup_surface_v2`.
//!
//! A popup surface is placed by the compositor next to the text cursor and is
//! never given keyboard focus, so opening it cannot deactivate the text input
//! the way a separate `kime-candidate-window` toplevel does.

use std::fs::File;
use std::io::Write;
use std::os::fd::FromRawFd;

use ab_glyph::{point, Font, FontVec, GlyphId, PxScale, ScaleFont};
use kime_engine_core::{CandidateState, CANDIDATE_PAGE_SIZE};

/// Sizes in logical pixels; multiplied by the buffer scale when drawing.
const FONT_SIZE: f32 = 18.0;
const PADDING: f32 = 6.0;
const ROW_SPACING: f32 = 4.0;
const COLUMN_GAP: f32 = 10.0;
const MAX_WIDTH: f32 = 520.0;

const BACKGROUND: u32 = 0xff_20_22_28;
const HIGHLIGHT: u32 = 0xff_3a_5f_9a;
const HOVER: u32 = 0xff_30_34_3d;
const PRESSED: u32 = 0xff_2d_4a_78;
const TEXT: u32 = 0xff_e6_e6_e6;
const DIM: u32 = 0xff_8c_90_99;

/// Font and layout for the candidate list. Pure: produces pixels, owns no
/// Wayland objects.
pub struct CandidateRenderer {
    font: FontVec,
}

/// An ARGB8888 image, row-major, `width * height` pixels.
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u32>,
    /// Vertical extent `(top, bottom)` in buffer pixels of each row on the
    /// page, in page order, for hit testing pointer input.
    pub rows: Vec<(f32, f32)>,
}

impl Image {
    /// The page row under buffer-pixel height `y`, if any.
    pub fn row_at(&self, y: f32) -> Option<usize> {
        row_at(&self.rows, y)
    }
}

impl CandidateRenderer {
    pub fn new(font_data: Vec<u8>, index: u32) -> Option<Self> {
        if font_data.is_empty() {
            return None;
        }
        FontVec::try_from_vec_and_index(font_data, index)
            .ok()
            .map(|font| Self { font })
    }

    fn measure(&self, px: PxScale, text: &str) -> f32 {
        let scaled = self.font.as_scaled(px);
        let mut width = 0.0;
        let mut prev: Option<GlyphId> = None;
        for ch in text.chars() {
            let id = self.font.glyph_id(ch);
            if let Some(prev) = prev {
                width += scaled.kern(prev, id);
            }
            width += scaled.h_advance(id);
            prev = Some(id);
        }
        width
    }

    /// Draw `text` with its baseline at `y`, clipped at `max_x` with an
    /// ellipsis.
    #[allow(clippy::too_many_arguments)]
    fn draw_text(
        &self,
        image: &mut Image,
        px: PxScale,
        x: f32,
        y: f32,
        max_x: f32,
        text: &str,
        color: u32,
    ) {
        let scaled = self.font.as_scaled(px);
        let ellipsis = self.font.glyph_id('…');
        let ellipsis_width = scaled.h_advance(ellipsis);
        let total = self.measure(px, text);
        let clip = x + total > max_x;

        let mut caret = x;
        let mut prev: Option<GlyphId> = None;
        let mut glyphs: Vec<(GlyphId, f32)> = Vec::new();

        for ch in text.chars() {
            let id = self.font.glyph_id(ch);
            if let Some(prev) = prev {
                caret += scaled.kern(prev, id);
            }
            let advance = scaled.h_advance(id);
            if clip && caret + advance > max_x - ellipsis_width {
                glyphs.push((ellipsis, caret));
                break;
            }
            glyphs.push((id, caret));
            caret += advance;
            prev = Some(id);
        }

        for (id, gx) in glyphs {
            let glyph = id.with_scale_and_position(px, point(gx, y));
            let Some(outlined) = self.font.outline_glyph(glyph) else {
                continue;
            };
            let bounds = outlined.px_bounds();
            outlined.draw(|ox, oy, coverage| {
                let px = bounds.min.x as i64 + ox as i64;
                let py = bounds.min.y as i64 + oy as i64;
                if px < 0 || py < 0 || px >= image.width as i64 || py >= image.height as i64 {
                    return;
                }
                let i = py as usize * image.width as usize + px as usize;
                image.pixels[i] = blend(image.pixels[i], color, coverage);
            });
        }
    }

    /// Draw the current page. `hover` and `pressed` are page rows under the
    /// pointer and under a held mouse button; `pressed` wins over the keyboard
    /// highlight, which wins over `hover`.
    pub fn render(
        &self,
        candidates: &CandidateState,
        scale: i32,
        hover: Option<usize>,
        pressed: Option<usize>,
    ) -> Image {
        let s = scale.max(1) as f32;
        let px = PxScale::from(FONT_SIZE * s);
        let scaled = self.font.as_scaled(px);
        let padding = PADDING * s;
        let gap = COLUMN_GAP * s;
        let row_height = (scaled.ascent() - scaled.descent() + ROW_SPACING * s).ceil();

        let entries = candidates.page_entries();
        let page_start = candidates.page() * CANDIDATE_PAGE_SIZE;
        let paged = candidates.page_count() > 1;

        let labels: Vec<String> = (0..entries.len())
            .map(|i| format!("{}.", (i + 1) % CANDIDATE_PAGE_SIZE))
            .collect();
        let label_width = labels
            .iter()
            .map(|l| self.measure(px, l))
            .fold(0.0, f32::max);
        let hanja_width = entries
            .iter()
            .map(|(hanja, _)| self.measure(px, hanja))
            .fold(0.0, f32::max);
        let meaning_width = entries
            .iter()
            .map(|(_, meaning)| self.measure(px, meaning))
            .fold(0.0, f32::max);
        let footer = format!("{}/{}", candidates.page() + 1, candidates.page_count());

        let hanja_x = padding + label_width + gap;
        let meaning_x = hanja_x + hanja_width + gap;
        let natural = meaning_x + meaning_width + padding;
        let width = natural
            .max(if paged {
                self.measure(px, &footer) + 2.0 * padding
            } else {
                0.0
            })
            .min(MAX_WIDTH * s)
            .ceil();
        let rows = entries.len() + usize::from(paged);
        let height = (2.0 * padding + rows as f32 * row_height).ceil();

        let mut image = Image {
            width: width as u32,
            height: height as u32,
            pixels: vec![BACKGROUND; width as usize * height as usize],
            rows: Vec::with_capacity(entries.len()),
        };
        let max_x = width - padding;

        for (i, (hanja, meaning)) in entries.iter().enumerate() {
            let top = padding + i as f32 * row_height;
            image.rows.push((top, top + row_height));
            let background = if pressed == Some(i) {
                Some(PRESSED)
            } else if page_start + i == candidates.cursor() {
                Some(HIGHLIGHT)
            } else if hover == Some(i) {
                Some(HOVER)
            } else {
                None
            };
            if let Some(color) = background {
                fill_rect(&mut image, 0.0, top, width, row_height, color);
            }
            let baseline = top + (ROW_SPACING * s / 2.0) + scaled.ascent();
            self.draw_text(&mut image, px, padding, baseline, max_x, &labels[i], DIM);
            self.draw_text(&mut image, px, hanja_x, baseline, max_x, hanja, TEXT);
            self.draw_text(&mut image, px, meaning_x, baseline, max_x, meaning, TEXT);
        }

        if paged {
            let top = padding + entries.len() as f32 * row_height;
            let baseline = top + (ROW_SPACING * s / 2.0) + scaled.ascent();
            let x = width - padding - self.measure(px, &footer);
            self.draw_text(&mut image, px, x, baseline, width, &footer, DIM);
        }

        image
    }
}

/// The row of `rows` (as in [`Image::rows`]) under buffer-pixel height `y`.
pub fn row_at(rows: &[(f32, f32)], y: f32) -> Option<usize> {
    rows.iter()
        .position(|&(top, bottom)| (top..bottom).contains(&y))
}

fn fill_rect(image: &mut Image, x: f32, y: f32, w: f32, h: f32, color: u32) {
    let x0 = (x.max(0.0) as u32).min(image.width);
    let y0 = (y.max(0.0) as u32).min(image.height);
    let x1 = ((x + w).ceil() as u32).min(image.width);
    let y1 = ((y + h).ceil() as u32).min(image.height);
    for row in y0..y1 {
        let start = (row * image.width) as usize;
        image.pixels[start + x0 as usize..start + x1 as usize].fill(color);
    }
}

/// Blend an opaque `fg` over an opaque `bg` with `coverage` in 0..=1.
fn blend(bg: u32, fg: u32, coverage: f32) -> u32 {
    let a = coverage.clamp(0.0, 1.0);
    let channel = |shift: u32| {
        let b = ((bg >> shift) & 0xff) as f32;
        let f = ((fg >> shift) & 0xff) as f32;
        ((b + (f - b) * a).round() as u32) << shift
    };
    0xff00_0000 | channel(16) | channel(8) | channel(0)
}

/// Copy an image into a fresh anonymous file for a `wl_shm_pool`.
pub fn image_to_memfd(image: &Image) -> std::io::Result<File> {
    // SAFETY: plain syscall with a NUL-terminated name; the returned fd is
    // owned by the `File` from here on.
    let fd = unsafe { libc::memfd_create(c"kime-candidates".as_ptr(), libc::MFD_CLOEXEC) };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    let mut file = unsafe { File::from_raw_fd(fd) };
    let bytes: Vec<u8> = image.pixels.iter().flat_map(|p| p.to_le_bytes()).collect();
    file.write_all(&bytes)?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blend_endpoints() {
        assert_eq!(blend(0xff000000, 0xffffffff, 0.0), 0xff000000);
        assert_eq!(blend(0xff000000, 0xffffffff, 1.0), 0xffffffff);
    }

    #[test]
    fn fill_rect_is_clipped() {
        let mut image = Image {
            width: 4,
            height: 4,
            pixels: vec![0; 16],
            rows: Vec::new(),
        };
        fill_rect(&mut image, 2.0, 2.0, 10.0, 10.0, 1);
        assert_eq!(image.pixels.iter().filter(|&&p| p == 1).count(), 4);
    }

    #[test]
    fn row_at_hits_half_open_rows() {
        let image = Image {
            width: 1,
            height: 1,
            pixels: vec![0],
            rows: vec![(6.0, 30.0), (30.0, 54.0)],
        };
        assert_eq!(image.row_at(0.0), None);
        assert_eq!(image.row_at(6.0), Some(0));
        assert_eq!(image.row_at(29.9), Some(0));
        assert_eq!(image.row_at(30.0), Some(1));
        assert_eq!(image.row_at(54.0), None);
    }
}

/// Render a real dictionary page with the configured font to the raw file named
/// by `KIME_POPUP_DUMP` (u32 width, u32 height, then ARGB8888 pixels), for
/// eyeballing the layout: `KIME_POPUP_DUMP=/tmp/p.raw cargo test -- --ignored`.
#[cfg(test)]
#[test]
#[ignore]
fn dump_sample_page() {
    let Ok(path) = std::env::var("KIME_POPUP_DUMP") else {
        return;
    };
    let config = kime_engine_core::Config::default();
    let (font, index) = config.candidate_font.clone();
    let renderer = CandidateRenderer::new(font, index).expect("candidate_font");
    let mut engine = kime_engine_core::InputEngine::new(&config);
    engine.set_frontend_draws_candidates(true);
    engine.set_input_category(kime_engine_core::InputCategory::Hangul);
    for code in [kime_engine_core::KeyCode::R, kime_engine_core::KeyCode::K] {
        engine.press_key(kime_engine_core::Key::normal(code), &config);
    }
    assert!(engine.set_input_mode(kime_engine_core::InputMode::Hanja));
    for code in [
        kime_engine_core::KeyCode::Right,
        kime_engine_core::KeyCode::Down,
    ] {
        engine.press_key(kime_engine_core::Key::normal(code), &config);
    }
    let image = renderer.render(engine.candidates().unwrap(), 2, Some(4), None);
    let mut bytes = Vec::new();
    bytes.extend(image.width.to_le_bytes());
    bytes.extend(image.height.to_le_bytes());
    bytes.extend(image.pixels.iter().flat_map(|p| p.to_le_bytes()));
    std::fs::write(path, bytes).unwrap();
}
