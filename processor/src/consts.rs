//! Shared read-only configuration, loaded once at startup.
//!
//! The constants used to travel through every builder as a `Ctx` parameter;
//! they are global state by nature (one data set per run), so a `OnceLock` keeps
//! the builders free of plumbing.

use std::sync::OnceLock;

use crate::model::{Consts, LinkTitleType};

static CONSTS: OnceLock<Consts> = OnceLock::new();

pub fn init(consts: Consts) {
    if CONSTS.set(consts).is_err() {
        panic!("shared constants are initialized more than once");
    }
}

fn get() -> &'static Consts {
    CONSTS
        .get()
        .expect("shared constants are initialized before use")
}

pub fn copyright() -> &'static str {
    &get().copyright
}

pub fn mirror_title() -> &'static str {
    &get().mirror_title
}

pub fn image_root() -> &'static str {
    &get().image_root
}

pub fn redirect_root() -> &'static str {
    &get().redirect_root
}

pub fn link_label(kind: LinkTitleType) -> &'static str {
    get().link_titles.get(kind)
}
