use dioxus::prelude::*;

#[derive(Clone, Default, PartialEq)]
pub enum WarningAndError {
    #[default]
    None,
    Warning(String),
    Error(String),
}

impl WarningAndError {
    pub fn is_warning(&self) -> bool {
        match self {
            WarningAndError::None => false,
            WarningAndError::Warning(_) => true,
            WarningAndError::Error(_) => false,
        }
    }

    pub fn is_error(&self) -> bool {
        match self {
            WarningAndError::None => false,
            WarningAndError::Warning(_) => false,
            WarningAndError::Error(_) => true,
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct PrimaryButtonProps {
    pub label: String,

    #[props(default)]
    pub description: String,

    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub onclick: EventHandler<MouseEvent>,
}

#[derive(Clone, PartialEq, Props)]
pub struct SecondaryButtonProps {
    pub label: String,

    #[props(default)]
    pub description: String,

    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub onclick: EventHandler<MouseEvent>,
}

#[derive(Clone, PartialEq, Props)]
pub struct TertiaryButtonProps {
    pub label: String,

    #[props(default)]
    pub description: String,

    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub onclick: EventHandler<MouseEvent>,
}

#[derive(Clone, PartialEq, Props)]
pub struct InputFieldProps {
    pub value: String,

    #[props(default)]
    pub label: String,

    #[props(default)]
    pub description: String,

    #[props(default)]
    pub placeholder: String,

    #[props(default)]
    pub error: WarningAndError,

    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub oninput: EventHandler<FormEvent>,
}

#[derive(Clone, PartialEq, Props)]
pub struct InputFieldWithListProps<const N: usize> {
    pub value: String,

    #[props(default)]
    pub label: String,

    #[props(default)]
    pub description: String,

    #[props(default)]
    pub placeholder: String,

    #[props(default)]
    pub error: WarningAndError,

    #[props(default)]
    pub list: Vec<[String; N]>,

    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub oninput: EventHandler<FormEvent>,
    #[props(default)]
    pub onselect: EventHandler<usize>,
}

#[derive(Clone, PartialEq, Props)]
pub struct CheckBoxProps {
    pub value: bool,

    #[props(default)]
    pub label: String,

    #[props(default)]
    pub description: String,

    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub onclick: EventHandler<MouseEvent>,
}

#[derive(Clone, PartialEq, Props)]
pub struct ComboBoxProps {
    pub value: Option<String>,

    #[props(default)]
    pub list: Vec<String>,

    #[props(default)]
    pub label: String,

    #[props(default)]
    pub description: String,

    #[props(default)]
    pub error: WarningAndError,

    #[props(default = false)]
    pub disabled: bool,

    #[props(default)]
    pub onselect: EventHandler<usize>,
}

#[derive(Clone, PartialEq, Props)]
pub struct CardProps {
    pub children: Element,
}

#[derive(Clone, PartialEq, Props)]
pub struct OverlayProps {
    #[props(default)]
    pub onclick: EventHandler<MouseEvent>,
    pub children: Element,
}

#[derive(Clone, PartialEq, Props)]
pub struct TooltipProps {
    /// The text shown in the bubble. Empty means no tooltip at all.
    pub text: String,

    pub children: Element,
}
