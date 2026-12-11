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
pub fn PrimaryButton(props: ButtonProps) -> Element {
    rsx! {
        Tooltip { text: props.description.clone(),
            button {
                class: "btn btn--primary",
                disabled: props.disabled,
                onclick: props.onclick,
                span { class: "btn__label", "{props.label}" }
            }
        }
    }
}

#[component]
pub fn SecondaryButton(props: ButtonProps) -> Element {
    rsx! {
        Tooltip { text: props.description.clone(),
            button {
                class: "btn btn--secondary",
                disabled: props.disabled,
                onclick: props.onclick,
                span { class: "btn__label", "{props.label}" }
            }
        }
    }
}

#[component]
pub fn TertiaryButton(props: ButtonProps) -> Element {
    rsx! {
        Tooltip { text: props.description.clone(),
            button {
                class: "btn btn--tertiary",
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
            div {
                class: "field",
                class: if has_value { "field--filled" },
                class: if props.error.is_error() { "field--error" },
                class: if props.error.is_warning() { "field--warning" },
                class: if props.disabled { "field--disabled" },

                div { class: "field__control",
                    input {
                        class: "field__box",
                        r#type: "text",
                        placeholder: "{placeholder}",
                        value: "{value}",
                        disabled: props.disabled,
                        oninput: props.oninput,
                    }

                    if !label.is_empty() {
                        label { class: "field__label", "{label}" }
                    }
                }

                match &props.error {
                    WarningAndError::None => rsx! {},
                    WarningAndError::Warning(s) | WarningAndError::Error(s) => rsx! {
                        label { class: "field__message", "{s}" }
                    },
                }
            }
        }
    }
}

#[component]
fn Show() -> Element {
    rsx! {
        svg {
            class: "field__icon",
            "viewBox": "0 0 24 24",
            "fill": "none",
            "stroke": "currentColor",
            "stroke-width": "2",
            "stroke-linecap": "round",
            "stroke-linejoin": "round",
            "aria-hidden": "true",
            path { d: "M17.94 17.94A10.07 10.07 0 0 1 12 20c-7 0-11-8-11-8a18.45 18.45 0 0 1 5.06-5.94M9.9 4.24A9.12 9.12 0 0 1 12 4c7 0 11 8 11 8a18.5 18.5 0 0 1-2.16 3.19m-6.72-1.07a3 3 0 1 1-4.24-4.24" }
            line {
                "x1": "1",
                "y1": "1",
                "x2": "23",
                "y2": "23",
            }
        }
    }
}

#[component]
fn Hide() -> Element {
    rsx! {
        svg {
            class: "field__icon",
            "viewBox": "0 0 24 24",
            "fill": "none",
            "stroke": "currentColor",
            "stroke-width": "2",
            "stroke-linecap": "round",
            "stroke-linejoin": "round",
            "aria-hidden": "true",
            path { d: "M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z" }
            circle { cx: "12", cy: "12", r: "3" }
        }
    }
}

#[component]
pub fn PasswordField(props: InputFieldProps) -> Element {
    let mut visible = use_signal(|| false);

    let value = props.value.clone();
    let placeholder = props.placeholder.clone();
    let label = props.label.clone();
    let has_value = !value.is_empty();
    let is_visible = visible();

    let icon = if is_visible { Show() } else { Hide() };

    rsx! {
        Tooltip { text: props.description.clone(),
            div {
                class: "field field--password",
                class: if has_value { "field--filled" },
                class: if props.error.is_error() { "field--error" },
                class: if props.error.is_warning() { "field--warning" },
                class: if props.disabled { "field--disabled" },

                div { class: "field__control",
                    input {
                        class: "field__box",
                        r#type: if is_visible { "text" } else { "password" },
                        placeholder: "{placeholder}",
                        value: "{value}",
                        disabled: props.disabled,
                        oninput: props.oninput,
                    }

                    if !label.is_empty() {
                        label { class: "field__label", "{label}" }
                    }

                    button {
                        r#type: "button",
                        class: "field__action",
                        disabled: props.disabled,
                        "aria-pressed": "{is_visible}",
                        onclick: move |_| visible.set(!visible()),
                        {icon}
                    }
                }

                match &props.error {
                    WarningAndError::None => rsx! {},
                    WarningAndError::Warning(s) | WarningAndError::Error(s) => rsx! {
                        label { class: "field__message", "{s}" }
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
            div {
                class: "field",
                class: if has_value { "field--filled" },
                class: if props.error.is_error() { "field--error" },
                class: if props.error.is_warning() { "field--warning" },
                class: if props.disabled { "field--disabled" },

                div { class: "field__control",
                    input {
                        class: "field__box",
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
                        label { class: "field__label", "{label}" }
                    }

                    if show_list {
                        div {
                            class: "menu menu--grid",
                            style: "grid-template-columns: repeat({cols}, auto);",
                            for (index, item) in props.list.iter().enumerate() {
                                div {
                                    class: "menu__item",
                                    onmousedown: move |e: MouseEvent| {
                                        e.prevent_default();
                                        props.onselect.call(index);
                                        open.set(false);
                                    },
                                    for part in item.iter() {
                                        span { class: "menu__cell", "{part}" }
                                    }
                                }
                            }
                        }
                    }
                }

                match &props.error {
                    WarningAndError::None => rsx! {},
                    WarningAndError::Warning(s) | WarningAndError::Error(s) => rsx! {
                        label { class: "field__message", "{s}" }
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
    let selected_text = props.value.clone().unwrap_or_default();
    let show_list = open() && !props.disabled && !props.list.is_empty();

    rsx! {
        Tooltip { text: props.description.clone(),
            div {
                class: "field field--select",
                class: if has_value { "field--filled" },
                class: if props.error.is_error() { "field--error" },
                class: if props.error.is_warning() { "field--warning" },
                class: if props.disabled { "field--disabled" },

                div { class: "field__control",
                    div {
                        class: "field__box",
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
                        label { class: "field__label", "{props.label}" }
                    }

                    if show_list {
                        div { class: "menu",
                            for (i, item) in props.list.iter().enumerate() {
                                div {
                                    class: "menu__item",
                                    class: if props.value.as_deref() == Some(item.as_str()) { "menu__item--selected" },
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
                    WarningAndError::Warning(s) | WarningAndError::Error(s) => rsx! {
                        label { class: "field__message", "{s}" }
                    },
                }
            }
        }
    }
}

#[component]
pub fn CardVisible(props: CardProps) -> Element {
    rsx! {
        div {
            onclick: move |e: MouseEvent| e.stop_propagation(),
            class: "card card--visible",
            {props.children}
        }
    }
}

#[component]
pub fn Card(props: CardProps) -> Element {
    rsx! {
        div { onclick: move |e: MouseEvent| e.stop_propagation(), class: "card", {props.children} }
    }
}

#[component]
pub fn Overlay(props: OverlayProps) -> Element {
    rsx! {
        div { onclick: props.onclick, class: "overlay", {props.children} }
    }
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
        span { class: "tooltip",
            {props.children}
            span { class: "tooltip__bubble", role: "tooltip", "{props.text}" }
        }
    }
}
