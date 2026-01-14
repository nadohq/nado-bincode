#![cfg(all(feature = "derive", feature = "std"))]

use nado_bincode::{Decode, Encode};

#[derive(Encode, Decode)]
pub enum TypeOfFile {
    Unknown = -1,
}
