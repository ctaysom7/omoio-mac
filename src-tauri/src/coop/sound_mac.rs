//! The Mac half of sound.rs. Not written yet: a Core Audio process tap is what
//! it takes, which macOS has from 14.4 on.

use crate::coop::peer::Out;
use crate::coop::{Running, Trouble};
use std::sync::Arc;

pub fn sound(_pid: u32, _out: Arc<dyn Out>, _silent: impl Fn() + Send + 'static) -> Result<Running, Trouble> {
    Err(Trouble::NoSound)
}

pub struct Outputs(());

impl Outputs {
    pub fn new() -> Outputs {
        Outputs(())
    }

    pub fn now(&mut self) -> Option<String> {
        None
    }
}
