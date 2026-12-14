use crate::models::address::Address;
use serde::Serialize;

/// Currency of the payment
#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "UPPERCASE")]
pub enum Currency {
    Chf,
    Eur,
}

/// Type of the payment reference
#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "UPPERCASE")]
pub enum ReferenceType {
    /// QR reference (27 digits, used with a QR-IBAN)
    Qrr,
    /// Creditor reference (ISO 11649)
    Scor,
    /// No reference
    Non,
}

/// The decoded content of a Swiss QR bill
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct QRData {
    pub iban: String,
    /// The creditor
    pub recipient_address: Address,
    /// The ultimate debtor, if given
    pub sender_address: Option<Address>,
    /// Amount as written in the QR code (e.g. `"50.00"`), if given
    pub amount: Option<String>,
    pub currency: Currency,
    pub reference_type: ReferenceType,
    pub reference: Option<String>,
    /// Unstructured message
    pub message: Option<String>,
    /// Structured billing information (e.g. `//S1/...`)
    pub billing_information: Option<String>,
}
