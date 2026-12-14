use std::path::PathBuf;

type BoxError = Box<dyn std::error::Error + Send + Sync>;

/// An error that prevents an input file from being decoded at all
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The file extension is not one of `pdf`, `png`, `jpg` or `jpeg`
    #[error("Unsupported file format: {}", .0.display())]
    UnsupportedFormat(PathBuf),

    /// The file could not be read
    #[error("Failed to read {}", .path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    /// The file could not be decoded as an image
    #[error("Failed to load image {}", .path.display())]
    Image {
        path: PathBuf,
        #[source]
        source: BoxError,
    },

    /// The file could not be parsed as a PDF
    #[error("Failed to parse PDF {}", .path.display())]
    Pdf {
        path: PathBuf,
        #[source]
        source: BoxError,
    },

    /// A rendered PDF page did not have the expected buffer size
    #[error("Failed to render page {page} of PDF {}", .path.display())]
    PdfRender { path: PathBuf, page: usize },
}

/// An error in the content of a QR code that was found, e.g. because it is not a valid Swiss QR bill
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ParseError {
    #[error("First line is not 'SPC'")]
    InvalidHeader,
    #[error("Only version 0200 is supported")]
    UnsupportedVersion,
    #[error("Only coding type 1 (UTF-8) is supported")]
    UnsupportedCodingType,
    #[error("Missing IBAN")]
    MissingIban,
    #[error("Only CH and LI IBANs are supported")]
    UnsupportedIban,
    #[error("Missing address type")]
    MissingAddressType,
    #[error("Only address types K and S are supported")]
    UnsupportedAddressType,
    #[error("Missing {0}")]
    MissingAddressField(&'static str),
    #[error("Missing currency")]
    MissingCurrency,
    #[error("Only CHF and EUR currencies are supported")]
    UnsupportedCurrency,
    #[error("Missing reference type")]
    MissingReferenceType,
    #[error("Only reference types NON, QRR, and SCOR are supported")]
    UnsupportedReferenceType,
    #[error("Missing reference")]
    MissingReference,
    #[error("Reference is empty")]
    EmptyReference,
    #[error("Missing trailing 'EPD'")]
    MissingTrailer,
}
