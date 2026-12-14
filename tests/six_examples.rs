mod common;

use common::decode;
use swiss_qr_bill_decoder::{Address, AddressType, Currency, QRData, ReferenceType};

#[test]
fn six_example_01() {
    let actual = decode("tests/data/six_examples/01.png");

    let expected = [QRData {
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
        message: Some("Payment of travel".to_string()),
        billing_information: None,
    }];

    assert_eq!(actual.len(), expected.len());
    assert_eq!(actual[0], expected[0]);
}

#[test]
fn six_example_02() {
    let actual = decode("tests/data/six_examples/02.png");

    let expected = [QRData {
        iban: "CH4431999123000889012".to_string(),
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
        amount: Some("1949.75".to_string()),
        currency: Currency::Chf,
        reference_type: ReferenceType::Qrr,
        reference: Some("210000000003139471430009017".to_string()),
        message: Some("Order from 15.10.2020".to_string()),
        billing_information: Some("//S1/10/1234/11/201021/30/102673386/32/7.7/40/0:30".to_string()),
    }];

    assert_eq!(actual.len(), expected.len());
    assert_eq!(actual[0], expected[0]);
}

#[test]
fn six_example_03() {
    let actual = decode("tests/data/six_examples/03.png");

    let expected = [QRData {
        iban: "CH5204835012345671000".to_string(),
        recipient_address: Address {
            address_type: AddressType::Structured,
            name: "Sample Foundation".to_string(),
            address_line_1: "PO Box ".to_string(),
            address_line_2: "3001 Bern".to_string(),
            country: "CH".to_string(),
        },
        sender_address: None,
        amount: None,
        currency: Currency::Chf,
        reference_type: ReferenceType::Non,
        reference: None,
        message: None,
        billing_information: None,
    }];

    assert_eq!(actual.len(), expected.len());
    assert_eq!(actual[0], expected[0]);
}

#[test]
fn six_example_04() {
    let actual = decode("tests/data/six_examples/04.png");

    let expected = [QRData {
        iban: "CH5800791123000889012".to_string(),
        recipient_address: Address {
            address_type: AddressType::Structured,
            name: "Muster Krankenkasse".to_string(),
            address_line_1: "Musterstrasse 12".to_string(),
            address_line_2: "8000 Seldwyla".to_string(),
            country: "CH".to_string(),
        },
        sender_address: Some(Address {
            address_type: AddressType::Structured,
            name: "Sarah Beispiel".to_string(),
            address_line_1: "Musterstrasse 1".to_string(),
            address_line_2: "8000 Seldwyla".to_string(),
            country: "CH".to_string(),
        }),
        amount: Some("211.00".to_string()),
        currency: Currency::Chf,
        reference_type: ReferenceType::Scor,
        reference: Some("RF240191230100405JSH0438".to_string()),
        message: None,
        billing_information: None,
    }];

    assert_eq!(actual.len(), expected.len());
    assert_eq!(actual[0], expected[0]);
}

#[test]
fn six_example_05() {
    let actual = decode("tests/data/six_examples/05.png");

    let expected = [QRData {
        iban: "CH5800791123000889012".to_string(),
        recipient_address: Address {
            address_type: AddressType::Structured,
            name: "Max Muster & Söhne".to_string(),
            address_line_1: "Musterstrasse 123".to_string(),
            address_line_2: "9490 Vaduz".to_string(),
            country: "LI".to_string(),
        },
        sender_address: Some(Address {
            address_type: AddressType::Structured,
            name: "Sarah Beispiel".to_string(),
            address_line_1: "Musterstrasse 1".to_string(),
            address_line_2: "8000 Seldwyla".to_string(),
            country: "CH".to_string(),
        }),
        amount: Some("199.95".to_string()),
        currency: Currency::Chf,
        reference_type: ReferenceType::Scor,
        reference: Some("RF18539007547034".to_string()),
        message: None,
        billing_information: None,
    }];

    assert_eq!(actual.len(), expected.len());
    assert_eq!(actual[0], expected[0]);
}

#[test]
fn six_example_06() {
    let actual = decode("tests/data/six_examples/06.png");

    let expected = [QRData {
        iban: "CH5800791123000889012".to_string(),
        recipient_address: Address {
            address_type: AddressType::Structured,
            name: "Max Muster & Söhne".to_string(),
            address_line_1: "Musterstrasse 123".to_string(),
            address_line_2: "8000 Seldwyla".to_string(),
            country: "CH".to_string(),
        },
        sender_address: Some(Address {
            address_type: AddressType::Structured,
            name: "Sarah Beispiel".to_string(),
            address_line_1: "Musterstrasse 1".to_string(),
            address_line_2: "78462 Konstanz".to_string(),
            country: "DE".to_string(),
        }),
        amount: Some("199.95".to_string()),
        currency: Currency::Chf,
        reference_type: ReferenceType::Scor,
        reference: Some("RF18539007547034".to_string()),
        message: None,
        billing_information: None,
    }];

    assert_eq!(actual.len(), expected.len());
    assert_eq!(actual[0], expected[0]);
}
