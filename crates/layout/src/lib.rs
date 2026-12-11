//! Style-agnostic layout primitives.
//! Render `StyleInjector {}` once at the app root, then use the components.

mod layouts;
mod options;

use dioxus::prelude::*;
pub use layouts::*;
pub use options::*;

const STYLES: Asset = asset!("/assets/style.css");

#[component]
pub fn LayoutInjector() -> Element {
    rsx! {
        Stylesheet { href: STYLES }
    }
}
