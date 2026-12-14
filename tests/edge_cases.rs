mod common;

use common::decode;
use swiss_qr_bill_decoder::{Address, AddressType, Currency, QRData, ReferenceType};

#[test]
fn minimal_png() {
    let actual = decode("tests/data/minimal.png");

    assert_eq!(actual.len(), 1);
    assert_eq!(actual[0], expected_minimal());
}

#[test]
fn minimal_jpg() {
    let actual = decode("tests/data/minimal.jpg");

    assert_eq!(actual.len(), 1);
    assert_eq!(actual[0], expected_minimal());
}

#[test]
fn minimal_jpeg() {
    let actual = decode("tests/data/minimal.jpeg");

    assert_eq!(actual.len(), 1);
    assert_eq!(actual[0], expected_minimal());
}

#[test]
fn minimal_pdf() {
    let actual = decode("tests/data/minimal.pdf");

    assert_eq!(actual.len(), 1);
    assert_eq!(actual[0], expected_minimal());
}

#[test]
fn full_png() {
    let actual = decode("tests/data/full.png");

    assert_eq!(actual.len(), 1);
    assert_eq!(actual[0], expected_full());
}

#[test]
fn full_jpg() {
    let actual = decode("tests/data/full.jpg");

    assert_eq!(actual.len(), 1);
    assert_eq!(actual[0], expected_full());
}

#[test]
fn full_jpeg() {
    let actual = decode("tests/data/full.jpeg");

    assert_eq!(actual.len(), 1);
    assert_eq!(actual[0], expected_full());
}

#[test]
fn full_pdf() {
    let actual = decode("tests/data/full.pdf");

    assert_eq!(actual.len(), 1);
    assert_eq!(actual[0], expected_full());
}

#[test]
fn rotated_png() {
    let actual = decode("tests/data/rotated.png");

    assert_eq!(actual.len(), 1);
    assert_eq!(actual[0], expected_rotated());
}

#[test]
fn rotated_jpg() {
    let actual = decode("tests/data/rotated.jpg");

    assert_eq!(actual.len(), 1);
    assert_eq!(actual[0], expected_rotated());
}

#[test]
fn rotated_jpeg() {
    let actual = decode("tests/data/rotated.jpeg");

    assert_eq!(actual.len(), 1);
    assert_eq!(actual[0], expected_rotated());
}

#[test]
fn rotated_pdf() {
    let actual = decode("tests/data/rotated.pdf");

    assert_eq!(actual.len(), 1);
    assert_eq!(actual[0], expected_rotated());
}

#[test]
fn double_png() {
    let actual = decode("tests/data/double.png");

    let expected = [expected_double_1(), expected_double_2()];

    assert_eq!(actual.len(), expected.len());
    assert_eq!(actual[0], expected[0]);
    assert_eq!(actual[1], expected[1]);
}

#[test]
fn double_jpg() {
    let actual = decode("tests/data/double.jpg");

    let expected = [expected_double_1(), expected_double_2()];

    assert_eq!(actual.len(), expected.len());
    assert_eq!(actual[0], expected[0]);
    assert_eq!(actual[1], expected[1]);
}

#[test]
fn double_jpeg() {
    let actual = decode("tests/data/double.jpeg");

    let expected = [expected_double_1(), expected_double_2()];

    assert_eq!(actual.len(), expected.len());
    assert_eq!(actual[0], expected[0]);
    assert_eq!(actual[1], expected[1]);
}

#[test]
fn double_pdf() {
    let actual = decode("tests/data/double.pdf");
    let expected = [expected_double_1(), expected_double_2()];

    assert_eq!(actual.len(), expected.len());
    assert_eq!(actual[0], expected[0]);
    assert_eq!(actual[1], expected[1]);
}

#[test]
fn none_png() {
    let actual = decode("tests/data/none.png");

    assert!(actual.is_empty());
}

#[test]
fn none_jpg() {
    let actual = decode("tests/data/none.jpg");

    assert!(actual.is_empty());
}

#[test]
fn none_jpeg() {
    let actual = decode("tests/data/none.jpeg");

    assert!(actual.is_empty());
}

#[test]
fn none_pdf() {
    let actual = decode("tests/data/none.pdf");

    assert!(actual.is_empty());
}

pub fn expected_minimal() -> QRData {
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

pub fn expected_full() -> QRData {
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

pub fn expected_rotated() -> QRData {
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

pub fn expected_double_1() -> QRData {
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

pub fn expected_double_2() -> QRData {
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
