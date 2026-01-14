#![cfg(feature = "derive")]

extern crate nado_bincode as nado_bincode_new;

// Make sure that the `nado_bincode` crate exists, just symlink it to `core.
extern crate core as nado_bincode;

#[derive(nado_bincode_new::Encode)]
#[nado_bincode(crate = "nado_bincode_new")]
#[allow(dead_code)]
struct DeriveRenameTest {
    a: u32,
    b: u32,
}
