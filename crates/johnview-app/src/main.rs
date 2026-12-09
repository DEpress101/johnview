//! `johnview` — the desktop viewer binary.
//!
//! Thin entry over the [`johnview_app`] library: platform attributes live
//! here, everything else behind the library boundary.

#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    johnview_app::main_entry();
}
