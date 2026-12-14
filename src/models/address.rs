use serde::Serialize;

/// How the parts of an address are encoded in the QR code
#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AddressType {
    /// `S`: street, building number, postal code and town in separate fields
    #[serde(rename = "S")]
    Structured,
    /// `K`: two free-form address lines
    #[serde(rename = "K")]
    Combined,
}

/// The address of the creditor or the debtor
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct Address {
    pub address_type: AddressType,
    pub name: String,
    /// Structured: `<street> <building number>`; combined: the first address line
    pub address_line_1: String,
    /// Structured: `<postal code> <town>`; combined: the second address line
    pub address_line_2: String,
    /// Two-letter ISO 3166-1 country code
    pub country: String,
}
