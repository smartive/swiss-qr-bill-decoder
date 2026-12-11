use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{render, PixmapSettings, RenderCache, RenderSettings};
use image::{DynamicImage, RgbaImage};

/// Render resolution in DPI. PDF user space is 72 units per inch.
const DPI: f32 = 400.0;

/// Render every page of a PDF file to an image
pub fn convert_to_images(file_input: &str) -> Vec<DynamicImage> {
    let data = std::fs::read(file_input).expect("Failed to read PDF file");
    let pdf = Pdf::new(data).expect("Failed to parse PDF file");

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
        .map(|page| {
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
            .expect("Rendered PDF page has an unexpected buffer size");
            DynamicImage::ImageRgba8(image)
        })
        .collect()
}
