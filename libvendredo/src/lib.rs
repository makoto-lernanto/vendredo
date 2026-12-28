//! La inferenca kerno de Vendredo.
//!
//! Vendredo estas modelo el du submodeloj — **Kodo** (kodo kaj oficejo) kaj
//! **Vido** (ĉiutaga vivo kaj kompreno de homoj) — kiuj kunhavas la saman
//! motoron. Ĉi tiu biblioteko estas `no_std`, sen `alloc`, sen
//! `unsafe_code`, sen eksteraj dependaĵoj kaj nur entjera.
//!
//! La normiga plano estas `docs/PLANO.md`. La unua mejloŝtono (M0) liveras
//! la statikajn limojn kaj ilian validigon; la transformila motoro venas en
//! M1–M2.

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod eraro;
pub mod limoj;

#[cfg(kani)]
mod pruvoj;
