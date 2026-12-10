//! Standalone Web entry point; the Host still owns ACP sessions.

#[cfg(target_family = "wasm")]
extern crate gpui_kit as gpui;
#[cfg(target_family = "wasm")]
mod web;
