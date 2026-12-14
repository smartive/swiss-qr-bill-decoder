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

use image::imageops::FilterType;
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

fn extract_qr_data(img: &DynamicImage) -> Vec<Result<QRData, ParseError>> {
    let original = img.to_luma8();

    let decoded = decode_qr_from_grayscale(original.clone());
    if !decoded.is_empty() {
        return decoded;
    }

    let contrast = image::imageops::contrast(&original, CONTRAST);
    let decoded = decode_qr_from_grayscale(contrast);
    if !decoded.is_empty() {
        return decoded;
    }

    let thresholded = threshold_image(&original, THRESHOLD);
    let decoded = decode_qr_from_grayscale(thresholded);
    if !decoded.is_empty() {
        return decoded;
    }

    let inverted = invert_image(&original);
    let decoded = decode_qr_from_grayscale(inverted.clone());
    if !decoded.is_empty() {
        return decoded;
    }

    let thresholded_inverted = threshold_image(&inverted, THRESHOLD);
    let decoded = decode_qr_from_grayscale(thresholded_inverted);
    if !decoded.is_empty() {
        return decoded;
    }

    for candidate in [
        image::imageops::rotate90(&original),
        image::imageops::rotate180(&original),
        image::imageops::rotate270(&original),
    ] {
        let decoded = decode_qr_from_grayscale(candidate);
        if !decoded.is_empty() {
            return decoded;
        }
    }

    for candidate in [
        image::imageops::resize(
            &original,
            original.width() * 2,
            original.height() * 2,
            FilterType::Nearest,
        ),
        image::imageops::resize(
            &original,
            (original.width() / 2).max(1),
            (original.height() / 2).max(1),
            FilterType::Triangle,
        ),
    ] {
        let decoded = decode_qr_from_grayscale(candidate);
        if !decoded.is_empty() {
            return decoded;
        }
    }

    Vec::new()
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
    image::imageops::invert(&mut inverted);
    inverted
}

fn threshold_image(img: &GrayImage, threshold: u8) -> GrayImage {
    let mut thresholded = img.clone();
    for pixel in thresholded.pixels_mut() {
        pixel[0] = if pixel[0] > threshold { 255 } else { 0 };
    }
    thresholded
}
