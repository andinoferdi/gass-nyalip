//! The engine of Gass Nyalip. Everything between the page and the graphics card is in here: the road and the land beside it,
//! the world that is built from code, the ride with its traffic and its rival, sound, and the picture.
// The capital letters are the names that the formulas have: X and Y of a road, U and F of a camera.
#![allow(non_snake_case, non_upper_case_globals)]
#![allow(clippy::too_many_arguments, clippy::type_complexity, clippy::needless_range_loop, clippy::excessive_precision)]

mod armada;
mod arus;
mod build;
mod bungkus;
mod car;
mod chassis;
mod debu;
mod fx;
mod gambar;
mod game;
mod gpu;
mod ground;
mod halang;
mod jaga;
mod jalan;
mod jls_data;
mod juru;
mod kendali;
mod klip;
mod larik;
mod layar;
mod light;
mod loose;
mod lukis;
mod math;
mod mobil;
mod mulai;
mod mutu;
mod noise;
mod orang;
mod panggung;
mod papan;
#[cfg(target_arch = "wasm32")]
mod pekerja;
mod pengemudi;
mod resolusi;
mod rocks;
mod run_coast;
mod rusak;
mod saingan;
mod see;
mod siasat;
mod suara;
mod surya;
mod tapak;
mod tepi;
mod tubuh;
mod tumble;
mod tumbuk;
mod warga;
mod web;
mod world;

#[cfg(test)]
mod tes;
