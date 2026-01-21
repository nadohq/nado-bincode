#![cfg(all(feature = "std", feature = "derive"))]

extern crate std;

use std::collections::BTreeMap;

#[derive(nado_bincode::Encode)]
struct AllTypes(BTreeMap<u8, AllTypes>);

#[test]
fn test_issue_459() {
    let _result =
        nado_bincode::encode_to_vec(AllTypes(BTreeMap::new()), nado_bincode::config::standard());
}
