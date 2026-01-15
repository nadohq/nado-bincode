//! Implementations for types from the `ethers` crate.

use crate::{
    de::{BorrowDecode, BorrowDecoder, Decode, Decoder},
    enc::{Encode, Encoder},
    error::DecodeError,
    impl_borrow_decode,
};
use ethers::types::H160;

impl Encode for H160 {
    fn encode<E: Encoder>(&self, encoder: &mut E) -> Result<(), crate::error::EncodeError> {
        // H160 is a tuple struct containing [u8; 20]
        // We encode it as a byte array
        self.0.encode(encoder)
    }
}

impl<Context> Decode<Context> for H160 {
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        // Decode the inner [u8; 20] array and wrap it in H160
        let bytes: [u8; 20] = Decode::decode(decoder)?;
        Ok(H160(bytes))
    }
}

impl_borrow_decode!(H160);
