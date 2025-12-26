#![feature(proc_macro_hygiene)]
#![allow(non_snake_case)]

use smashline::*;
mod mario;
mod tas_ai;

#[skyline::main(name = "ultimate_tas_mario")]
pub fn main() {
    mario::install();
}
