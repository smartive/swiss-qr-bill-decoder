mod common;

use common::decode;
use swiss_qr_bill_decoder::{Address, AddressType, Currency, QRData, ReferenceType};

/// Generate one test per file format for `tests/data/<name>.<format>`
macro_rules! test_all_formats {
    ($($name:ident => $expected:expr;)*) => {$(
        mod $name {
            use super::*;

            fn check(format: &str) {
                let path = format!("tests/data/{}.{format}", stringify!($name));
                assert_eq!(decode(&path), $expected, "{path}");
            }

            #[test]
            fn png() {
                check("png");
            }

            #[test]
            fn jpg() {
                check("jpg");
            }

            #[test]
            fn jpeg() {
                check("jpeg");
            }

            #[test]
            fn pdf() {
                check("pdf");
            }
        }
    )*};
}

test_all_formats! {
    minimal => [expected_minimal()];
    full => [expected_full()];
    rotated => [expected_rotated()];
    double => [expected_double_1(), expected_double_2()];
    none => [] as [QRData; 0];
}

fn expected_minimal() -> QRData {
    QRData {
        iban: "CH4289144165265158476".to_string(),
        recipient_address: Address {
            address_type: AddressType::Structured,
            name: "A".to_string(),
            address_line_1: " ".to_string(),
            address_line_2: "8000 Zürich".to_string(),
            country: "CH".to_string(),
        },
        sender_address: None,
        amount: None,
        currency: Currency::Chf,
        reference_type: ReferenceType::Non,
        reference: None,
        message: None,
        billing_information: None,
    }
}

fn expected_full() -> QRData {
    QRData {
        iban: "CH3389144927977473182".to_string(),
        recipient_address: Address {
            address_type: AddressType::Structured,
            name: "Test Recipient AG".to_string(),
            address_line_1: "Teststreet 42a".to_string(),
            address_line_2: "9000 Zürich".to_string(),
            country: "CH".to_string(),
        },
        sender_address: Some(Address {
            address_type: AddressType::Structured,
            name: "Sender AG".to_string(),
            address_line_1: "Senderstreet 99C".to_string(),
            address_line_2: "1234 Sendertown".to_string(),
            country: "AT".to_string(),
        }),
        amount: Some("1337.42".to_string()),
        currency: Currency::Eur,
        reference_type: ReferenceType::Scor,
        reference: Some("RF541234".to_string()),
        message: Some("This is a test Message".to_string()),
        billing_information: None,
    }
}

fn expected_rotated() -> QRData {
    QRData {
        iban: "CH3389144927977473182".to_string(),
        recipient_address: Address {
            address_type: AddressType::Structured,
            name: "Test Recipient AG".to_string(),
            address_line_1: "Teststreet 42a".to_string(),
            address_line_2: "9000 Zürich".to_string(),
            country: "CH".to_string(),
        },
        sender_address: Some(Address {
            address_type: AddressType::Structured,
            name: "Sender AG".to_string(),
            address_line_1: "Senderstreet 99C".to_string(),
            address_line_2: "1234 Sendertown".to_string(),
            country: "AT".to_string(),
        }),
        amount: Some("1337.42".to_string()),
        currency: Currency::Eur,
        reference_type: ReferenceType::Scor,
        reference: Some("RF541234".to_string()),
        message: Some("This is a test Message".to_string()),
        billing_information: None,
    }
}

fn expected_double_1() -> QRData {
    QRData {
        iban: "CH3389144927977473182".to_string(),
        recipient_address: Address {
            address_type: AddressType::Structured,
            name: "Test Recipient AG".to_string(),
            address_line_1: "Teststreet 42a".to_string(),
            address_line_2: "9000 Zürich".to_string(),
            country: "CH".to_string(),
        },
        sender_address: Some(Address {
            address_type: AddressType::Structured,
            name: "Sender AG".to_string(),
            address_line_1: "Senderstreet 99C".to_string(),
            address_line_2: "1234 Sendertown".to_string(),
            country: "AT".to_string(),
        }),
        amount: Some("1337.42".to_string()),
        currency: Currency::Eur,
        reference_type: ReferenceType::Scor,
        reference: Some("RF541234".to_string()),
        message: Some("This is a test Message".to_string()),
        billing_information: None,
    }
}

fn expected_double_2() -> QRData {
    QRData {
        iban: "CH4289144165265158476".to_string(),
        recipient_address: Address {
            address_type: AddressType::Structured,
            name: "A".to_string(),
            address_line_1: " ".to_string(),
            address_line_2: "8000 Zürich".to_string(),
            country: "CH".to_string(),
        },
        sender_address: None,
        amount: None,
        currency: Currency::Chf,
        reference_type: ReferenceType::Non,
        reference: None,
        message: None,
        billing_information: None,
    }
}
