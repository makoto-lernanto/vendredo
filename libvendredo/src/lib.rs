//! La inferenca kerno de Vendredo.
//!
//! Vendredo estas modelo el du submodeloj — **Kodo** (kodo kaj oficejo) kaj
//! **Vido** (ĉiutaga vivo kaj kompreno de homoj) — kiuj kunhavas la saman
//! motoron. Ĉi tiu biblioteko estas `no_std`, sen `alloc`, sen
//! `unsafe_code`, sen eksteraj dependaĵoj kaj nur entjera.
//!
//! La normiga plano estas `docs/PLANO.md`. M0 liveris la statikajn limojn
//! kaj ties validigon; M1 aldonis la entjeran kalkulan tavolon (Q16.16,
//! saturigo, tensoroj, matrico, LUT-oj, entjera sqrt kaj PRNG); M2 aldonas
//! la transformilan motoron: vortaron, bajtnivelan tokenizilon, RMSNorm,
//! RoPE, kaŭzan MHA kun KV-kaŝmemoro, SwiGLU, eligtavolon kaj elektilon.

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod agoj;
pub mod atento;
pub mod elektilo;
pub mod eraro;
pub mod fiksa;
pub mod kasmemoro;
pub mod limoj;
pub mod matrico;
pub mod tensoro;
pub mod tokenizilo;
pub mod transformilo;
pub mod vortaro;

#[cfg(kani)]
mod pruvoj;
