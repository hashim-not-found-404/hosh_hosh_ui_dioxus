/// Spacing and track size. `Zero` means "none".
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Size {
    Zero,
    Xs,
    #[default]
    Sm,
    Md,
    Lg,
    Xl,
}

impl Size {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Size::Zero => "zero",
            Size::Xs => "xs",
            Size::Sm => "sm",
            Size::Md => "md",
            Size::Lg => "lg",
            Size::Xl => "xl",
        }
    }
}

/// Cross-axis alignment (`align-items`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Align {
    Start,
    Center,
    End,
    #[default]
    Stretch,
}

impl Align {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Align::Start => "start",
            Align::Center => "center",
            Align::End => "end",
            Align::Stretch => "stretch",
        }
    }
}

/// Main-axis distribution (`justify-content`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Justify {
    #[default]
    Start,
    Center,
    End,
    Between,
    Around,
}

impl Justify {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Justify::Start => "start",
            Justify::Center => "center",
            Justify::End => "end",
            Justify::Between => "between",
            Justify::Around => "around",
        }
    }
}

/// Maximum width of a `Page`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum PageWidth {
    Narrow,
    #[default]
    Standard,
    Wide,
}

impl PageWidth {
    pub(crate) fn key(self) -> &'static str {
        match self {
            PageWidth::Narrow => "narrow",
            PageWidth::Standard => "standard",
            PageWidth::Wide => "wide",
        }
    }
}

/// Which side a `Sidebar` sits on.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Side {
    #[default]
    Left,
    Right,
}

impl Side {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Side::Left => "left",
            Side::Right => "right",
        }
    }
}

/// Corner a `Pinned` element is fixed to.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    #[default]
    BottomRight,
}

impl Corner {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Corner::TopLeft => "top-left",
            Corner::TopRight => "top-right",
            Corner::BottomLeft => "bottom-left",
            Corner::BottomRight => "bottom-right",
        }
    }
}
