//! The same GPUI source reader, embedded without Host or execution authority.

#[cfg(target_family = "wasm")]
extern crate gpui_kit as gpui;
#[cfg(target_family = "wasm")]
mod web;
