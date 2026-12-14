//! # Simple program to read Swiss invoice QR codes from PDF or PNG files and extract relevant data
//!
//! This program reads QR codes from Swiss invoices and outputs the relevant data as JSON.
//!
//! See [the standard definition](https://www.six-group.com/de/products-services/banking-services/payment-standardization/standards/qr-bill.html#ig-qr-bill-v2.3)

mod error;
pub mod models;
mod pdf_converter;
mod qr_parser;

pub use crate::error::{Error, ParseError};
pub use crate::models::address::{Address, AddressType};
pub use crate::models::qr_data::{Currency, QRData, ReferenceType};

use image::imageops::{self, FilterType};
use image::{DynamicImage, GrayImage};
use rayon::prelude::*;
use rqrr::PreparedImage;
use std::path::Path;

const CONTRAST: f32 = 40.0;
const THRESHOLD: u8 = 180;

/// Find and decode all QR codes in a PDF, PNG or JPEG file.
///
/// Returns an error if the file cannot be read. Otherwise returns one entry per QR code
/// found, in page order: the decoded bill, or a [`ParseError`] if the QR code is not a
/// valid Swiss QR bill.
pub fn get_qr_bill_data(
    file_path: impl AsRef<Path>,
) -> Result<Vec<Result<QRData, ParseError>>, Error> {
    let images = load_images(file_path.as_ref())?;

    Ok(images
        .into_par_iter()
        .flat_map(|img| extract_qr_data(&img))
        .collect())
}

fn load_images(file_path: &Path) -> Result<Vec<DynamicImage>, Error> {
    let extension = file_path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase);

    match extension.as_deref() {
        Some("pdf") => pdf_converter::convert_to_images(file_path),
        Some("png" | "jpg" | "jpeg") => {
            let image = image::open(file_path).map_err(|source| Error::Image {
                path: file_path.to_path_buf(),
                source: source.into(),
            })?;
            Ok(vec![image])
        }
        _ => Err(Error::UnsupportedFormat(file_path.to_path_buf())),
    }
}

/// Image variants to try in order, until one of them contains a decodable QR code
const CANDIDATES: &[fn(&GrayImage) -> GrayImage] = &[
    |img| img.clone(),
    |img| imageops::contrast(img, CONTRAST),
    |img| threshold_image(img, THRESHOLD),
    invert_image,
    |img| threshold_image(&invert_image(img), THRESHOLD),
    |img| imageops::rotate90(img),
    |img| imageops::rotate180(img),
    |img| imageops::rotate270(img),
    upscale_2x,
    |img| {
        let (width, height) = ((img.width() / 2).max(1), (img.height() / 2).max(1));
        imageops::resize(img, width, height, FilterType::Triangle)
    },
];

fn extract_qr_data(img: &DynamicImage) -> Vec<Result<QRData, ParseError>> {
    let original = img.to_luma8();

    CANDIDATES
        .iter()
        .map(|transform| decode_qr_from_grayscale(transform(&original)))
        .find(|decoded| !decoded.is_empty())
        .unwrap_or_default()
}

fn decode_qr_from_grayscale(img: GrayImage) -> Vec<Result<QRData, ParseError>> {
    PreparedImage::prepare(img)
        .detect_grids()
        .into_iter()
        .filter_map(|grid| grid.decode().ok())
        .map(|(_, content)| content.parse())
        .collect()
}

fn invert_image(img: &GrayImage) -> GrayImage {
    let mut inverted = img.clone();
    imageops::invert(&mut inverted);
    inverted
}

/// Double the image size by repeating every pixel.
///
/// Gives the same result as `imageops::resize` with `FilterType::Nearest`, but is about
/// ten times faster because it copies pixels instead of sampling them.
fn upscale_2x(img: &GrayImage) -> GrayImage {
    let (width, height) = img.dimensions();
    if width == 0 || height == 0 {
        return GrayImage::new(width * 2, height * 2);
    }
    let mut pixels = Vec::with_capacity(img.as_raw().len() * 4);
    for row in img.as_raw().chunks_exact(width as usize) {
        let row_start = pixels.len();
        for &pixel in row {
            pixels.extend_from_slice(&[pixel, pixel]);
        }
        pixels.extend_from_within(row_start..);
    }
    GrayImage::from_raw(width * 2, height * 2, pixels).expect("buffer holds 2x2 pixels per pixel")
}

fn threshold_image(img: &GrayImage, threshold: u8) -> GrayImage {
    let mut thresholded = img.clone();
    for pixel in thresholded.pixels_mut() {
        pixel[0] = if pixel[0] > threshold { 255 } else { 0 };
    }
    thresholded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upscale_2x_matches_nearest_resize() {
        let img = GrayImage::from_fn(7, 5, |x, y| image::Luma([(x * 31 + y * 17) as u8]));
        let expected = imageops::resize(&img, 14, 10, FilterType::Nearest);
        assert_eq!(upscale_2x(&img), expected);
    }

    #[test]
    fn upscale_2x_handles_empty_image() {
        assert_eq!(upscale_2x(&GrayImage::new(0, 3)).dimensions(), (0, 6));
    }
}
