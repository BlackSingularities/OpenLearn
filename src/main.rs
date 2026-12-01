//! Open Learn – uruchomienie programu na Windows (cały program jest w bibliotece `openlearn`).
#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

fn main() -> eframe::Result<()> {
    openlearn::run()
}
