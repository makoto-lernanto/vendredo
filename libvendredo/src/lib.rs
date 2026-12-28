//! La inferenca kerno de Vendredo.
//!
//! Vendredo estas modelo el du submodeloj — **Kodo** (kodo kaj oficejo) kaj
//! **Vido** (ĉiutaga vivo kaj kompreno de homoj) — kiuj kunhavas la saman
//! motoron. Ĉi tiu biblioteko estas `no_std`, sen `alloc`, sen
//! `unsafe_code`, sen eksteraj dependaĵoj kaj nur entjera.
//!
//! La normiga plano estas `docs/PLANO.md`. M0 liveris la statikajn limojn
//! kaj ties validigon; M1 aldonas la entjeran kalkulan tavolon: Q16.16,
//! saturigon, tensorojn, punktan produton, matricajn kernojn, LUT-ojn,
//! entjeran sqrt kaj PRNG. La transformila motoro venas en M2.

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod agoj;
pub mod elektilo;
pub mod eraro;
pub mod fiksa;
pub mod limoj;
pub mod matrico;
pub mod tensoro;

#[cfg(kani)]
mod pruvoj;
