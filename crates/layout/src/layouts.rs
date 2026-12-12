use crate::options::Align;
use crate::options::Corner;
use crate::options::Justify;
use crate::options::Side;
use crate::options::Size;
use dioxus::prelude::*;

// ---------- flow: children along one axis, or wrapped ----------

#[derive(Clone, PartialEq, Props)]
pub struct StackProps {
    #[props(default)]
    pub gap: Size,
    #[props(default)]
    pub align: Align,
    pub children: Element,
}

/// Children in one column, with an even gap between them.
#[component]
pub fn Stack(props: StackProps) -> Element {
    let class = format!(
        "layout-stack layout-gap--{} layout-align--{}",
        props.gap.key(),
        props.align.key(),
    );
    rsx! {
        div { class: "{class}", {props.children} }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct RowProps {
    #[props(default = Size::Md)]
    pub gap: Size,
    #[props(default = Align::Center)]
    pub align: Align,
    #[props(default)]
    pub justify: Justify,
    /// `true` wraps onto a new line when full. `false` keeps one line.
    #[props(default = true)]
    pub wrap: bool,
    pub children: Element,
}

/// Children side by side.
#[component]
pub fn Row(props: RowProps) -> Element {
    let wrap = if props.wrap {
        "layout-row--wrap"
    } else {
        "layout-row--nowrap"
    };
    let class = format!(
        "layout-row layout-gap--{} layout-align--{} layout-justify--{} {}",
        props.gap.key(),
        props.align.key(),
        props.justify.key(),
        wrap,
    );
    rsx! {
        div { class: "{class}", {props.children} }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct ClusterProps {
    #[props(default = Size::Sm)]
    pub gap: Size,
    #[props(default = Align::Center)]
    pub align: Align,
    #[props(default)]
    pub justify: Justify,
    pub children: Element,
}

/// A wrapping group, such as a set of buttons. Always wraps, with a tight gap.
#[component]
pub fn Cluster(props: ClusterProps) -> Element {
    let class = format!(
        "layout-cluster layout-gap--{} layout-align--{} layout-justify--{}",
        props.gap.key(),
        props.align.key(),
        props.justify.key(),
    );
    rsx! {
        div { class: "{class}", {props.children} }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct SplitProps {
    #[props(default = Size::Md)]
    pub gap: Size,
    #[props(default = Align::Center)]
    pub align: Align,
    /// Pinned to the start of the row.
    pub start: Element,
    /// Pinned to the end of the row. Pass `None` to leave it empty.
    pub end: Element,
}

/// One item at the start of a row and one at the end.
/// When the row is too narrow, the end item moves to the next line and stays right-aligned.
#[component]
pub fn Split(props: SplitProps) -> Element {
    let class = format!(
        "layout-split layout-gap--{} layout-align--{}",
        props.gap.key(),
        props.align.key(),
    );
    rsx! {
        div { class: "{class}",
            div { class: "layout-split__start", {props.start} }
            div { class: "layout-split__end", {props.end} }
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct GridProps {
    #[props(default = Size::Md)]
    pub gap: Size,
    /// Minimum width of each column. Columns grow to fill the row.
    #[props(default = Size::Sm)]
    pub min: Size,
    pub children: Element,
}

/// Equal columns. The number of columns depends on the available width.
#[component]
pub fn Grid(props: GridProps) -> Element {
    let class = format!(
        "layout-grid layout-gap--{} layout-grid--{}",
        props.gap.key(),
        props.min.key(),
    );
    rsx! {
        div { class: "{class}", {props.children} }
    }
}

// ---------- frame: structure around the content ----------

#[derive(Clone, PartialEq, Props)]
pub struct PageProps {
    pub children: Element,
}

#[component]
pub fn Page(props: PageProps) -> Element {
    rsx! {
        div { class: "layout-page", {props.children} }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct SidebarProps {
    #[props(default)]
    pub side: Side,
    #[props(default = Size::Md)]
    pub width: Size,
    /// The narrow column.
    pub sidebar: Element,
    /// The main content, which takes the remaining width.
    pub children: Element,
}

/// A fixed-width column beside a fluid main area.
/// Stacks vertically on narrow screens, with the sidebar first.
#[component]
pub fn Sidebar(props: SidebarProps) -> Element {
    let class = format!(
        "layout-sidebar layout-sidebar--{} layout-sidebar-width--{}",
        props.side.key(),
        props.width.key(),
    );
    rsx! {
        div { class: "{class}",
            div { class: "layout-sidebar__aside", {props.sidebar} }
            div { class: "layout-sidebar__main", {props.children} }
        }
    }
}

/// Centers its children in both directions, filling the parent.
#[component]
pub fn Center(children: Element) -> Element {
    rsx! {
        div { class: "layout-center", {children} }
    }
}

/// Takes all the free space in its row or column, pushing its siblings apart.
#[component]
pub fn Spacer() -> Element {
    rsx! {
        div { class: "layout-spacer" }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct ScrollProps {
    /// Maximum height before the content scrolls.
    #[props(default = Size::Md)]
    pub max_height: Size,
    pub children: Element,
}

/// Scrolls its content vertically once it reaches `max_height`.
#[component]
pub fn Scroll(props: ScrollProps) -> Element {
    let class = format!("layout-scroll layout-scroll--{}", props.max_height.key());
    rsx! {
        div { class: "{class}", {props.children} }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct LayerProps {
    pub children: Element,
}

/// Establishes a positioning context, so absolutely placed children
/// are positioned relative to this element.
#[component]
pub fn Layer(props: LayerProps) -> Element {
    rsx! {
        div { class: "layout-layer", {props.children} }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct PinnedProps {
    #[props(default)]
    pub corner: Corner,
    pub children: Element,
}

/// Fixed to a corner of the window, for floating actions.
#[component]
pub fn Pinned(props: PinnedProps) -> Element {
    let class = format!("layout-pinned layout-pinned--{}", props.corner.key());
    rsx! {
        div { class: "{class}", {props.children} }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct LayersProps {
    pub children: Element,
}

/// Stacks its children in the same grid cell, so they overlap.
/// The cell is as big as the largest child, so a layer that is
/// larger than the others sets the size of the whole group.
#[component]
pub fn Layers(props: LayersProps) -> Element {
    rsx! {
        div { class: "layout-layers", {props.children} }
    }
}
