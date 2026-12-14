use swiss_qr_bill_decoder::{get_qr_bill_data, QRData};

/// Decode all QR bills in a file and fail the test on any error
pub fn decode(path: &str) -> Vec<QRData> {
    get_qr_bill_data(path)
        .unwrap_or_else(|err| panic!("failed to load {path}: {err}"))
        .into_iter()
        .collect::<Result<_, _>>()
        .unwrap_or_else(|err| panic!("failed to parse a QR code in {path}: {err}"))
}
