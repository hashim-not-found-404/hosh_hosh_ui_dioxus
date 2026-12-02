use prelude::document::Stylesheet;
use prelude::*;

const STYLES: Asset = asset!("/assets/style.css");

#[component]
pub fn StyleInjector() -> Element {
    rsx! {
        Stylesheet { href: STYLES }
    }
}

#[component]
pub fn PrimaryButton(props: PrimaryButtonProps) -> Element {
    rsx! {
        Tooltip { text: props.description.clone(),
            button {
                class: "btn btn--primary",
                class: if props.disabled { "btn--disabled" },
                disabled: props.disabled,
                onclick: props.onclick,
                span { class: "btn__label", "{props.label}" }
            }
        }
    }
}

#[component]
pub fn SecondaryButton(props: SecondaryButtonProps) -> Element {
    rsx! {
        Tooltip { text: props.description.clone(),
            button {
                class: "btn btn--secondary",
                class: if props.disabled { "btn--disabled" },
                disabled: props.disabled,
                onclick: props.onclick,
                span { class: "btn__label", "{props.label}" }
            }
        }
    }
}

#[component]
pub fn TertiaryButton(props: TertiaryButtonProps) -> Element {
    rsx! {
        Tooltip { text: props.description.clone(),
            button {
                class: "btn btn--tertiary",
                class: if props.disabled { "btn--disabled" },
                disabled: props.disabled,
                onclick: props.onclick,
                span { class: "btn__label", "{props.label}" }
            }
        }
    }
}

#[component]
pub fn InputField(props: InputFieldProps) -> Element {
    let value = props.value.clone();
    let placeholder = props.placeholder.clone();
    let label = props.label.clone();
    let has_value = !value.is_empty();

    rsx! {
        Tooltip { text: props.description.clone(),
            div { class: "input", class: if props.disabled { "input--disabled" },

                div { class: "input__control",
                    input {
                        class: "input__field",
                        class: if has_value { "input__field--has-value" },
                        class: if props.error.is_error() { "input__field--error" },
                        class: if props.error.is_warning() { "input__field--warnings" },
                        r#type: "text",
                        placeholder: "{placeholder}",
                        value: "{value}",
                        disabled: props.disabled,
                        oninput: props.oninput,
                    }

                    if !label.is_empty() {
                        label {
                            class: "input__label",
                            class: if has_value { "input__label--has-value" },
                            class: if props.error.is_error() { "input__label--error" },
                            class: if props.error.is_warning() { "input__label--warnings" },
                            "{label}"
                        }
                    }
                }

                match &props.error {
                    WarningAndError::None => rsx! {},
                    WarningAndError::Warning(s) => rsx! {
                        label { class: "input__error-label--warnings", "{s}" }
                    },
                    WarningAndError::Error(s) => rsx! {
                        label { class: "input__error-label--error", "{s}" }
                    },
                }
            }
        }
    }
}

#[component]
pub fn InputFieldWithList<const N: usize>(props: InputFieldWithListProps<N>) -> Element {
    let mut open = use_signal(|| false);
    let cols = N;

    let value = props.value.clone();
    let placeholder = props.placeholder.clone();
    let label = props.label.clone();
    let has_value = !value.is_empty();
    let show_list = open() && !props.list.is_empty() && !props.disabled;

    rsx! {
        Tooltip { text: props.description.clone(),
            div { class: "input", class: if props.disabled { "input--disabled" },

                div { class: "input__control",
                    input {
                        class: "input__field",
                        class: if has_value { "input__field--has-value" },
                        class: if props.error.is_error() { "input__field--error" },
                        class: if props.error.is_warning() { "input__field--warnings" },
                        r#type: "text",
                        placeholder: "{placeholder}",
                        value: "{value}",
                        disabled: props.disabled,
                        oninput: move |e| {
                            open.set(true);
                            props.oninput.call(e);
                        },
                        onfocus: move |_| open.set(true),
                        onblur: move |_| open.set(false),
                        onkeydown: move |e: KeyboardEvent| {
                            if e.key() == Key::Escape {
                                open.set(false);
                            }
                        },
                    }

                    if !label.is_empty() {
                        label {
                            class: "input__label",
                            class: if has_value { "input__label--has-value" },
                            class: if props.error.is_error() { "input__label--error" },
                            class: if props.error.is_warning() { "input__label--warnings" },
                            "{label}"
                        }
                    }

                    if show_list {
                        div {
                            class: "input__dropdown",
                            style: "grid-template-columns: repeat({cols}, auto);",
                            for (index, item) in props.list.iter().enumerate() {
                                div {
                                    class: "input__dropdown-item",
                                    onmousedown: move |e: MouseEvent| {
                                        e.prevent_default();
                                        props.onselect.call(index);
                                        open.set(false);
                                    },
                                    for part in item.iter() {
                                        span { class: "input__dropdown-part", "{part}" }
                                    }
                                }
                            }
                        }
                    }
                }

                match &props.error {
                    WarningAndError::None => rsx! {},
                    WarningAndError::Warning(s) => rsx! {
                        label { class: "input__error-label--warnings", "{s}" }
                    },
                    WarningAndError::Error(s) => rsx! {
                        label { class: "input__error-label--error", "{s}" }
                    },
                }
            }
        }
    }
}

#[component]
pub fn CheckBox(props: CheckBoxProps) -> Element {
    rsx! {
        Tooltip { text: props.description.clone(),
            div {
                class: "checkbox",
                class: if props.value { "checkbox--checked" },
                class: if props.disabled { "checkbox--disabled" },
                onclick: move |evt| {
                    if !props.disabled {
                        props.onclick.call(evt);
                    }
                },

                div { class: "checkbox__box",
                    div { class: "checkbox__check" }
                }

                if !props.label.is_empty() {
                    span { class: "checkbox__label", "{props.label}" }
                }
            }
        }
    }
}

#[component]
pub fn ComboBox(props: ComboBoxProps) -> Element {
    let mut open = use_signal(|| false);

    let has_value = props.value.is_some();
    let selected_text = props
        .value
        .and_then(|i| props.list.get(i).cloned())
        .unwrap_or_default();
    let show_list = open() && !props.disabled && !props.list.is_empty();

    rsx! {
        Tooltip { text: props.description.clone(),
            div { class: "combo", class: if props.disabled { "combo--disabled" },

                div { class: "combo__control",
                    div {
                        class: "combo__select",
                        class: if props.error.is_error() { "combo__select--error" },
                        role: "combobox",
                        tabindex: if props.disabled { "-1" } else { "0" },
                        onclick: move |_| {
                            if !props.disabled {
                                open.set(!open());
                            }
                        },
                        onblur: move |_| open.set(false),
                        onkeydown: move |e: KeyboardEvent| {
                            match e.key() {
                                Key::Escape => open.set(false),
                                Key::Enter => open.set(!open()),
                                Key::Character(c) if c == " " => open.set(!open()),
                                _ => {}
                            }
                        },
                        "{selected_text}"
                    }

                    if !props.label.is_empty() {
                        label {
                            class: "combo__label",
                            class: if has_value { "combo__label--has-value" },
                            class: if props.error.is_error() { "combo__label--error" },
                            "{props.label}"
                        }
                    }

                    if show_list {
                        div { class: "combo__list",
                            for (i, item) in props.list.iter().enumerate() {
                                div {
                                    class: "combo__item",
                                    class: if props.value == Some(i) { "combo__item--selected" },
                                    // mousedown fires before blur, so the choice isn't lost
                                    onmousedown: move |e: MouseEvent| {
                                        e.prevent_default();
                                        props.onselect.call(i);
                                        open.set(false);
                                    },
                                    "{item}"
                                }
                            }
                        }
                    }
                }

                match &props.error {
                    WarningAndError::None => rsx! {},
                    WarningAndError::Warning(s) => rsx! {
                        label { class: "input__error-label", "{s}" }
                    },
                    WarningAndError::Error(s) => rsx! {
                        label { class: "input__error-label", "{s}" }
                    },
                }
            }
        }
    }
}

#[derive(Clone, PartialEq, Props)]
struct TooltipProps {
    /// The text shown in the bubble. Empty means no tooltip at all.
    text: String,

    /// Wrap the block layout so the tooltip spans the full width of its child.
    #[props(default = false)]
    block: bool,

    /// The widget being described.
    children: Element,
}

#[component]
fn Tooltip(props: TooltipProps) -> Element {
    // No description: render the widget alone, with no wrapper or bubble.
    if props.text.is_empty() {
        return rsx! {
            {props.children}
        };
    }

    rsx! {
        span { class: "tooltip", class: if props.block { "tooltip--block" },
            {props.children}
            span { class: "tooltip__bubble", role: "tooltip", "{props.text}" }
        }
    }
}
