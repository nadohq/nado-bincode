#![cfg(feature = "derive")]

#[cfg(feature = "alloc")]
extern crate alloc;

use nado_bincode::error::DecodeError;

// Test 1: Basic test - missing field without default should fail
#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct OldVersion {
    pub a: u32,
    pub b: u8,
}

#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct NewVersionWithoutDefault {
    pub a: u32,
    pub b: u8,
    pub c: u16, // Missing default - should fail
}

#[test]
fn test_missing_field_without_default_fails() {
    let old = OldVersion { a: 42, b: 10 };
    let mut slice = [0u8; 100];
    let bytes_written = nado_bincode::encode_into_slice(
        old,
        &mut slice,
        nado_bincode::config::standard(),
    )
    .unwrap();

    // Try to decode old version into new version without default - should fail
    let result: Result<(NewVersionWithoutDefault, usize), DecodeError> =
        nado_bincode::decode_from_slice(&slice[..bytes_written], nado_bincode::config::standard());

    assert!(result.is_err());
    match result.unwrap_err() {
        DecodeError::UnexpectedEnd { .. } => {}
        e => panic!("Expected UnexpectedEnd, got {:?}", e),
    }
}

// Test 2: Basic test - missing field with default should work
#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct NewVersionWithDefault {
    pub a: u32,
    pub b: u8,
    #[nado_bincode(default)]
    pub c: u16, // Has default - should work
}

#[test]
fn test_missing_field_with_default_succeeds() {
    let old = OldVersion { a: 42, b: 10 };
    let mut slice = [0u8; 100];
    let bytes_written = nado_bincode::encode_into_slice(
        old,
        &mut slice,
        nado_bincode::config::standard(),
    )
    .unwrap();

    // Decode old version into new version with default - should succeed
    let (result, len): (NewVersionWithDefault, usize) =
        nado_bincode::decode_from_slice(&slice[..bytes_written], nado_bincode::config::standard())
            .unwrap();

    assert_eq!(result.a, 42);
    assert_eq!(result.b, 10);
    assert_eq!(result.c, 0); // Should be default value
    assert_eq!(len, bytes_written);
}

// Test 3: Multiple default fields
#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct OldVersion2 {
    pub a: u32,
}

#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct NewVersionMultipleDefaults {
    pub a: u32,
    #[nado_bincode(default)]
    pub b: u8,
    #[nado_bincode(default)]
    pub c: u16,
    #[nado_bincode(default)]
    pub d: i32,
}

#[test]
fn test_multiple_default_fields() {
    let old = OldVersion2 { a: 100 };
    let mut slice = [0u8; 100];
    let bytes_written = nado_bincode::encode_into_slice(
        old,
        &mut slice,
        nado_bincode::config::standard(),
    )
    .unwrap();

    let (result, _): (NewVersionMultipleDefaults, usize) =
        nado_bincode::decode_from_slice(&slice[..bytes_written], nado_bincode::config::standard())
            .unwrap();

    assert_eq!(result.a, 100);
    assert_eq!(result.b, 0u8);
    assert_eq!(result.c, 0u16);
    assert_eq!(result.d, 0i32);
}

// Test 4: Complex struct with default
#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq, Default)]
pub struct ComplexStruct {
    pub x: u32,
    pub y: u32,
}

#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct OldVersion3 {
    pub a: u32,
}

#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct NewVersionWithComplexStruct {
    pub a: u32,
    #[nado_bincode(default)]
    pub complex: ComplexStruct,
}

#[test]
fn test_complex_struct_default() {
    let old = OldVersion3 { a: 200 };
    let mut slice = [0u8; 100];
    let bytes_written = nado_bincode::encode_into_slice(
        old,
        &mut slice,
        nado_bincode::config::standard(),
    )
    .unwrap();

    let (result, _): (NewVersionWithComplexStruct, usize) =
        nado_bincode::decode_from_slice(&slice[..bytes_written], nado_bincode::config::standard())
            .unwrap();

    assert_eq!(result.a, 200);
    assert_eq!(result.complex, ComplexStruct { x: 0, y: 0 });
}

// Test 5: Enum with default
#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq, Default)]
pub enum TestEnum {
    #[default]
    VariantA,
    VariantB(u32),
    VariantC { value: u32 },
}

#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct OldVersion4 {
    pub a: u32,
}

#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct NewVersionWithEnum {
    pub a: u32,
    #[nado_bincode(default)]
    pub enum_field: TestEnum,
}

#[test]
fn test_enum_default() {
    let old = OldVersion4 { a: 300 };
    let mut slice = [0u8; 100];
    let bytes_written = nado_bincode::encode_into_slice(
        old,
        &mut slice,
        nado_bincode::config::standard(),
    )
    .unwrap();

    let (result, _): (NewVersionWithEnum, usize) =
        nado_bincode::decode_from_slice(&slice[..bytes_written], nado_bincode::config::standard())
            .unwrap();

    assert_eq!(result.a, 300);
    assert_eq!(result.enum_field, TestEnum::VariantA);
}

// Test 6: Vec with default
#[cfg(feature = "alloc")]
#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct OldVersion5 {
    pub a: u32,
}

#[cfg(feature = "alloc")]
#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct NewVersionWithVec {
    pub a: u32,
    #[nado_bincode(default)]
    pub vec_field: alloc::vec::Vec<u32>,
}

#[cfg(feature = "alloc")]
#[test]
fn test_vec_default() {
    let old = OldVersion5 { a: 400 };
    let mut slice = [0u8; 100];
    let bytes_written = nado_bincode::encode_into_slice(
        old,
        &mut slice,
        nado_bincode::config::standard(),
    )
    .unwrap();

    let (result, _): (NewVersionWithVec, usize) =
        nado_bincode::decode_from_slice(&slice[..bytes_written], nado_bincode::config::standard())
            .unwrap();

    assert_eq!(result.a, 400);
    assert_eq!(result.vec_field, alloc::vec::Vec::<u32>::new());
}

// Test 7: Option with default
#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct OldVersion6 {
    pub a: u32,
}

#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct NewVersionWithOption {
    pub a: u32,
    #[nado_bincode(default)]
    pub option_field: Option<u32>,
}

#[test]
fn test_option_default() {
    let old = OldVersion6 { a: 500 };
    let mut slice = [0u8; 100];
    let bytes_written = nado_bincode::encode_into_slice(
        old,
        &mut slice,
        nado_bincode::config::standard(),
    )
    .unwrap();

    let (result, _): (NewVersionWithOption, usize) =
        nado_bincode::decode_from_slice(&slice[..bytes_written], nado_bincode::config::standard())
            .unwrap();

    assert_eq!(result.a, 500);
    assert_eq!(result.option_field, None);
}

// Test 8: Nested struct with default
#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq, Default)]
pub struct NestedStruct {
    pub inner_a: u32,
    pub inner_b: u8,
}

#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct OldVersion7 {
    pub a: u32,
}

#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct NewVersionWithNestedStruct {
    pub a: u32,
    #[nado_bincode(default)]
    pub nested: NestedStruct,
}

#[test]
fn test_nested_struct_default() {
    let old = OldVersion7 { a: 600 };
    let mut slice = [0u8; 100];
    let bytes_written = nado_bincode::encode_into_slice(
        old,
        &mut slice,
        nado_bincode::config::standard(),
    )
    .unwrap();

    let (result, _): (NewVersionWithNestedStruct, usize) =
        nado_bincode::decode_from_slice(&slice[..bytes_written], nado_bincode::config::standard())
            .unwrap();

    assert_eq!(result.a, 600);
    assert_eq!(
        result.nested,
        NestedStruct {
            inner_a: 0,
            inner_b: 0
        }
    );
}

// Test 9: String with default
#[cfg(feature = "alloc")]
#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct OldVersion8 {
    pub a: u32,
}

#[cfg(feature = "alloc")]
#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct NewVersionWithString {
    pub a: u32,
    #[nado_bincode(default)]
    pub string_field: alloc::string::String,
}

#[cfg(feature = "alloc")]
#[test]
fn test_string_default() {
    let old = OldVersion8 { a: 700 };
    let mut slice = [0u8; 100];
    let bytes_written = nado_bincode::encode_into_slice(
        old,
        &mut slice,
        nado_bincode::config::standard(),
    )
    .unwrap();

    let (result, _): (NewVersionWithString, usize) =
        nado_bincode::decode_from_slice(&slice[..bytes_written], nado_bincode::config::standard())
            .unwrap();

    assert_eq!(result.a, 700);
    assert_eq!(result.string_field, "");
}

// Test 10: Array with default
#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct OldVersion9 {
    pub a: u32,
}

#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct NewVersionWithArray {
    pub a: u32,
    #[nado_bincode(default)]
    pub array_field: [u8; 4],
}

#[test]
fn test_array_default() {
    let old = OldVersion9 { a: 800 };
    let mut slice = [0u8; 100];
    let bytes_written = nado_bincode::encode_into_slice(
        old,
        &mut slice,
        nado_bincode::config::standard(),
    )
    .unwrap();

    let (result, _): (NewVersionWithArray, usize) =
        nado_bincode::decode_from_slice(&slice[..bytes_written], nado_bincode::config::standard())
            .unwrap();

    assert_eq!(result.a, 800);
    assert_eq!(result.array_field, [0u8; 4]);
}

// Test 11: Tuple with default
#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct OldVersion10 {
    pub a: u32,
}

#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct NewVersionWithTuple {
    pub a: u32,
    #[nado_bincode(default)]
    pub tuple_field: (u32, u8, i16),
}

#[test]
fn test_tuple_default() {
    let old = OldVersion10 { a: 900 };
    let mut slice = [0u8; 100];
    let bytes_written = nado_bincode::encode_into_slice(
        old,
        &mut slice,
        nado_bincode::config::standard(),
    )
    .unwrap();

    let (result, _): (NewVersionWithTuple, usize) =
        nado_bincode::decode_from_slice(&slice[..bytes_written], nado_bincode::config::standard())
            .unwrap();

    assert_eq!(result.a, 900);
    assert_eq!(result.tuple_field, (0u32, 0u8, 0i16));
}

// Test 12: Roundtrip - encode new version, decode as new version
#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct NewVersionRoundtrip {
    pub a: u32,
    #[nado_bincode(default)]
    pub b: u16,
}

#[test]
fn test_roundtrip_new_version() {
    let new = NewVersionRoundtrip { a: 1000, b: 200 };
    let expected_a = new.a;
    let expected_b = new.b;
    let mut slice = [0u8; 100];
    let bytes_written = nado_bincode::encode_into_slice(
        new,
        &mut slice,
        nado_bincode::config::standard(),
    )
    .unwrap();

    let (result, len): (NewVersionRoundtrip, usize) =
        nado_bincode::decode_from_slice(&slice[..bytes_written], nado_bincode::config::standard())
            .unwrap();

    assert_eq!(result.a, expected_a);
    assert_eq!(result.b, expected_b);
    assert_eq!(len, bytes_written);
}

// Test 13: Multiple levels of nesting with default
#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq, Default)]
pub struct Level1 {
    pub value: u32,
}

#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq, Default)]
pub struct Level2 {
    pub level1: Level1,
}

#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct OldVersion11 {
    pub a: u32,
}

#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct NewVersionWithNestedLevels {
    pub a: u32,
    #[nado_bincode(default)]
    pub level2: Level2,
}

#[test]
fn test_nested_levels_default() {
    let old = OldVersion11 { a: 1100 };
    let mut slice = [0u8; 100];
    let bytes_written = nado_bincode::encode_into_slice(
        old,
        &mut slice,
        nado_bincode::config::standard(),
    )
    .unwrap();

    let (result, _): (NewVersionWithNestedLevels, usize) =
        nado_bincode::decode_from_slice(&slice[..bytes_written], nado_bincode::config::standard())
            .unwrap();

    assert_eq!(result.a, 1100);
    assert_eq!(
        result.level2,
        Level2 {
            level1: Level1 { value: 0 }
        }
    );
}

// Test 14: Vec of structs with default
#[cfg(feature = "alloc")]
#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct OldVersion12 {
    pub a: u32,
}

#[cfg(feature = "alloc")]
#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct NewVersionWithVecOfStructs {
    pub a: u32,
    #[nado_bincode(default)]
    pub vec_of_structs: alloc::vec::Vec<ComplexStruct>,
}

#[cfg(feature = "alloc")]
#[test]
fn test_vec_of_structs_default() {
    let old = OldVersion12 { a: 1200 };
    let mut slice = [0u8; 100];
    let bytes_written = nado_bincode::encode_into_slice(
        old,
        &mut slice,
        nado_bincode::config::standard(),
    )
    .unwrap();

    let (result, _): (NewVersionWithVecOfStructs, usize) =
        nado_bincode::decode_from_slice(&slice[..bytes_written], nado_bincode::config::standard())
            .unwrap();

    assert_eq!(result.a, 1200);
    assert_eq!(result.vec_of_structs, alloc::vec::Vec::<ComplexStruct>::new());
}

// Test 15: Test that non-UnexpectedEnd errors still fail
#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct OldVersion13 {
    pub a: u32,
}

#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct NewVersionWithDefault15 {
    pub a: u32,
    #[nado_bincode(default)]
    pub b: u16,
}

#[test]
fn test_non_unexpected_end_error_fails() {
    // Create invalid data - empty slice, which will cause UnexpectedEnd when trying to read u32
    let invalid_slice = [];

    let result: Result<(NewVersionWithDefault15, usize), DecodeError> =
        nado_bincode::decode_from_slice(&invalid_slice, nado_bincode::config::standard());

    // Should fail with UnexpectedEnd, not use default for the first field
    assert!(result.is_err());
    match result.unwrap_err() {
        DecodeError::UnexpectedEnd { .. } => {}
        e => panic!("Expected UnexpectedEnd, got {:?}", e),
    }
}

// Test 16: Test that default fields work when data is present
#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct VersionWithDefaultField {
    pub a: u32,
    #[nado_bincode(default)]
    pub b: u16,
}

#[test]
fn test_default_field_with_data_present() {
    let full = VersionWithDefaultField { a: 1300, b: 500 };
    let expected_a = full.a;
    let expected_b = full.b;
    let mut slice = [0u8; 100];
    let bytes_written = nado_bincode::encode_into_slice(
        full,
        &mut slice,
        nado_bincode::config::standard(),
    )
    .unwrap();

    let (result, len): (VersionWithDefaultField, usize) =
        nado_bincode::decode_from_slice(&slice[..bytes_written], nado_bincode::config::standard())
            .unwrap();

    assert_eq!(result.a, expected_a);
    assert_eq!(result.b, expected_b);
    assert_eq!(len, bytes_written);
}

// Test 17: Test with bool default
#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct OldVersion14 {
    pub a: u32,
}

#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct NewVersionWithBool {
    pub a: u32,
    #[nado_bincode(default)]
    pub bool_field: bool,
}

#[test]
fn test_bool_default() {
    let old = OldVersion14 { a: 1400 };
    let mut slice = [0u8; 100];
    let bytes_written = nado_bincode::encode_into_slice(
        old,
        &mut slice,
        nado_bincode::config::standard(),
    )
    .unwrap();

    let (result, _): (NewVersionWithBool, usize) =
        nado_bincode::decode_from_slice(&slice[..bytes_written], nado_bincode::config::standard())
            .unwrap();

    assert_eq!(result.a, 1400);
    assert_eq!(result.bool_field, false);
}

// Test 18: Test with char default
#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct OldVersion15 {
    pub a: u32,
}

#[derive(nado_bincode::Encode, nado_bincode::Decode, PartialEq, Debug, Eq)]
pub struct NewVersionWithChar {
    pub a: u32,
    #[nado_bincode(default)]
    pub char_field: char,
}

#[test]
fn test_char_default() {
    let old = OldVersion15 { a: 1500 };
    let mut slice = [0u8; 100];
    let bytes_written = nado_bincode::encode_into_slice(
        old,
        &mut slice,
        nado_bincode::config::standard(),
    )
    .unwrap();

    let (result, _): (NewVersionWithChar, usize) =
        nado_bincode::decode_from_slice(&slice[..bytes_written], nado_bincode::config::standard())
            .unwrap();

    assert_eq!(result.a, 1500);
    assert_eq!(result.char_field, '\0');
}
