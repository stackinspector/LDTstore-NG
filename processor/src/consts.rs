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

/// The prefix of a route (`r`, `r2`, `mirror`) or an icon route.
pub fn route_base(key: &str) -> &'static str {
    let routes = &get().routes;
    match key {
        "icon" => &routes.icon,
        "tool_icon" => &routes.tool_icon,
        "r" => &routes.r,
        "r2" => &routes.r2,
        "mirror" => &routes.mirror,
        other => panic!("consts has no `{other}` route"),
    }
}

pub fn icon_url(name: &str) -> String {
    format!("{}{name}.webp", route_base("icon"))
}

pub fn tool_icon_url(name: &str) -> String {
    format!("{}{name}.webp", route_base("tool_icon"))
}

/// `action` is `r`, `r2` or `mirror`; the result keeps the trailing slash.
pub fn router_url(action: &str, name: &str) -> String {
    format!("{}{name}/", route_base(action))
}

pub fn link_label(kind: LinkTitleType) -> &'static str {
    get().link_titles.get(kind)
}
