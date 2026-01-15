#[cfg(feature = "alloc")]
mod impl_alloc;
#[cfg(feature = "alloc")]
pub use self::impl_alloc::*;

#[cfg(feature = "std")]
mod impl_std;
#[cfg(feature = "std")]
pub use self::impl_std::*;

#[cfg(feature = "derive")]
mod derive;
#[cfg(feature = "derive")]
pub use self::derive::*;

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub mod serde;

#[cfg(feature = "ethers")]
#[cfg_attr(docsrs, doc(cfg(feature = "ethers")))]
mod impl_ethers;
#[cfg(feature = "ethers")]
#[cfg_attr(docsrs, doc(cfg(feature = "ethers")))]
pub use self::impl_ethers::*;
