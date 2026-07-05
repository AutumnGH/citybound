// TODO: remove once https://github.com/rust-lang/rust/issues/54726 is resolved
#![feature(custom_inner_attributes)]
#![allow(clippy::new_without_default)]
extern crate serde;
extern crate kay;
extern crate compact;
#[macro_use]
extern crate compact_macros;

pub use serde::{Serialize, Deserialize};

pub mod units;
pub mod actors;
