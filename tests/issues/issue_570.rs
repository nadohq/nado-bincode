#![cfg(feature = "derive")]

#[derive(nado_bincode::Encode, nado_bincode::Decode)]
pub struct Eg<D, E> {
    data: (D, E),
}
