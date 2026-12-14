use crate::error::ParseError;
use crate::models::address::{Address, AddressType};
use crate::models::qr_data::{Currency, QRData, ReferenceType};
use std::str::{FromStr, Lines};

impl FromStr for QRData {
    type Err = ParseError;

    /// Parse the text content of a QR code according to the Swiss QR bill standard
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut lines = text.lines();

        check_line(&mut lines, "SPC", ParseError::InvalidHeader)?;
        check_line(&mut lines, "0200", ParseError::UnsupportedVersion)?;
        check_line(&mut lines, "1", ParseError::UnsupportedCodingType)?;

        let iban = match lines.next() {
            None | Some("") => return Err(ParseError::MissingIban),
            Some(iban) if iban.starts_with("CH") || iban.starts_with("LI") => iban.to_string(),
            Some(_) => return Err(ParseError::UnsupportedIban),
        };

        let recipient_address = parse_address(&mut lines)?.ok_or(ParseError::MissingAddressType)?;

        // Ultimate creditor: reserved for future use, always 7 empty lines
        skip_lines(&mut lines, 7);

        let amount = next_non_empty(&mut lines);
        let currency = match lines.next() {
            None | Some("") => return Err(ParseError::MissingCurrency),
            Some("CHF") => Currency::Chf,
            Some("EUR") => Currency::Eur,
            Some(_) => return Err(ParseError::UnsupportedCurrency),
        };

        let sender_address = parse_address(&mut lines)?;

        let reference_type = match lines.next() {
            None | Some("") => return Err(ParseError::MissingReferenceType),
            Some("QRR") => ReferenceType::Qrr,
            Some("SCOR") => ReferenceType::Scor,
            Some("NON") => ReferenceType::Non,
            Some(_) => return Err(ParseError::UnsupportedReferenceType),
        };

        let reference = match lines.next() {
            None => return Err(ParseError::MissingReference),
            Some("") if reference_type != ReferenceType::Non => {
                return Err(ParseError::EmptyReference)
            }
            Some("") => None,
            Some(reference) => Some(reference.trim().to_string()),
        };

        let message = next_non_empty(&mut lines);
        check_line(&mut lines, "EPD", ParseError::MissingTrailer)?;

        let billing_information = next_non_empty(&mut lines);

        Ok(Self {
            iban,
            recipient_address,
            sender_address,
            amount,
            currency,
            reference_type,
            reference,
            message,
            billing_information,
        })
    }
}

fn check_line(lines: &mut Lines, expected: &str, error: ParseError) -> Result<(), ParseError> {
    if lines.next() == Some(expected) {
        Ok(())
    } else {
        Err(error)
    }
}

fn skip_lines(lines: &mut Lines, count: usize) {
    lines.by_ref().take(count).for_each(drop);
}

fn next_non_empty(lines: &mut Lines) -> Option<String> {
    lines.next().filter(|s| !s.is_empty()).map(str::to_string)
}

fn next_field(lines: &mut Lines, field: &'static str) -> Result<String, ParseError> {
    lines
        .next()
        .map(str::to_string)
        .ok_or(ParseError::MissingAddressField(field))
}

/// Parse an address block (address type and 6 fields).
///
/// Returns `None` and skips the block if the address type is empty or missing.
fn parse_address(lines: &mut Lines) -> Result<Option<Address>, ParseError> {
    let address_type = match lines.next() {
        None | Some("") => {
            skip_lines(lines, 6);
            return Ok(None);
        }
        Some("S") => AddressType::Structured,
        Some("K") => AddressType::Combined,
        Some(_) => return Err(ParseError::UnsupportedAddressType),
    };

    let name = next_field(lines, "name")?;
    let street_or_address_line_1 = next_field(lines, "street or address line 1")?;
    let building_number_or_address_line_2 = next_field(lines, "building number or address line 2")?;
    let postal_code = next_field(lines, "postal code")?;
    let town = next_field(lines, "town")?;
    let country = next_field(lines, "country")?;

    let (address_line_1, address_line_2) = match address_type {
        AddressType::Combined => (street_or_address_line_1, building_number_or_address_line_2),
        AddressType::Structured => (
            format!("{street_or_address_line_1} {building_number_or_address_line_2}"),
            format!("{postal_code} {town}"),
        ),
    };

    Ok(Some(Address {
        address_type,
        name,
        address_line_1,
        address_line_2,
        country,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    #[test]
    fn test_parse_qr_code_data() -> Result<(), ParseError> {
        const MY_CONST: &str = indoc! {r#"
        SPC
        0200
        1
        CH6431961000004421557
        S
        Max Muster & Söhne
        Musterstrasse
        123
        8000
        Seldwyla
        CH







        50.00
        CHF
        S
        Simon Muster
        Musterstrasse
        1
        8000
        Seldwyla
        CH
        QRR
        000008207791225857421286694
        Bezahlung der Reise
        EPD
        //S1/10/1234/11/201021/30/102673386/32/7.7/40/0:30
        "#};

        let qr_code_data: QRData = MY_CONST.parse()?;

        let expected = QRData {
            iban: "CH6431961000004421557".to_string(),
            recipient_address: Address {
                address_type: AddressType::Structured,
                name: "Max Muster & Söhne".to_string(),
                address_line_1: "Musterstrasse 123".to_string(),
                address_line_2: "8000 Seldwyla".to_string(),
                country: "CH".to_string(),
            },
            sender_address: Some(Address {
                address_type: AddressType::Structured,
                name: "Simon Muster".to_string(),
                address_line_1: "Musterstrasse 1".to_string(),
                address_line_2: "8000 Seldwyla".to_string(),
                country: "CH".to_string(),
            }),
            amount: Some("50.00".to_string()),
            currency: Currency::Chf,
            reference_type: ReferenceType::Qrr,
            reference: Some("000008207791225857421286694".to_string()),
            message: Some("Bezahlung der Reise".to_string()),
            billing_information: Some(
                "//S1/10/1234/11/201021/30/102673386/32/7.7/40/0:30".to_string(),
            ),
        };

        assert_eq!(expected, qr_code_data);

        Ok(())
    }
}
