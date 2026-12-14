use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{render, PixmapSettings, RenderCache, RenderSettings};
use image::{DynamicImage, RgbaImage};
use std::path::Path;

use crate::error::Error;

/// Render resolution in DPI. PDF user space is 72 units per inch.
const DPI: f32 = 400.0;

/// Render every page of a PDF file to an image
pub fn convert_to_images(file_path: &Path) -> Result<Vec<DynamicImage>, Error> {
    let data = std::fs::read(file_path).map_err(|source| Error::Io {
        path: file_path.to_path_buf(),
        source,
    })?;
    let pdf = Pdf::new(data).map_err(|source| Error::Pdf {
        path: file_path.to_path_buf(),
        source: source.into(),
    })?;

    let cache = RenderCache::new();
    let interpreter_settings = InterpreterSettings::default();
    let render_settings = RenderSettings::default();
    let pixmap_settings = PixmapSettings {
        x_scale: DPI / 72.0,
        y_scale: DPI / 72.0,
        bg_color: WHITE,
    };

    pdf.pages()
        .iter()
        .enumerate()
        .map(|(index, page)| {
            let pixmap = render(
                page,
                &cache,
                &interpreter_settings,
                &render_settings,
                &pixmap_settings,
            );
            // The background is opaque white, so the premultiplied RGBA data
            // equals plain RGBA.
            let image = RgbaImage::from_raw(
                u32::from(pixmap.width()),
                u32::from(pixmap.height()),
                pixmap.data_as_u8_slice().to_vec(),
            )
            .ok_or_else(|| Error::PdfRender {
                path: file_path.to_path_buf(),
                page: index + 1,
            })?;
            Ok(DynamicImage::ImageRgba8(image))
        })
        .collect()
}
