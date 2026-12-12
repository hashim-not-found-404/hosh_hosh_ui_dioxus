use hosh_hosh_ui_dioxus::dioxus::launch;
use hosh_hosh_ui_dioxus::style_simple::*;
use hosh_hosh_ui_dioxus::*;

fn main() {
    launch(App);
}

fn role_names() -> Vec<String> {
    vec![
        "Admin".to_string(),
        "Editor".to_string(),
        "Viewer".to_string(),
    ]
}

fn people() -> Vec<[String; 2]> {
    vec![
        ["Hashem".to_string(), "Admin".to_string()],
        ["Sara".to_string(), "Editor".to_string()],
    ]
}

#[component]
fn App() -> Element {
    let mut clicks = use_signal(|| 0);
    let mut name = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut person = use_signal(String::new);
    let mut role = use_signal(|| None::<String>);
    let mut remember = use_signal(|| false);
    let mut overlay_open = use_signal(|| false);

    rsx! {
        StyleInjector {}
        LayoutInjector {}

        Page {
            Stack { gap: Size::Md,

                p { "StyleInjector, LayoutInjector: rendered above" }

                p { "PrimaryButton" }
                PrimaryButton {
                    label: "primary",
                    onclick: move |_| clicks.set(clicks() + 1),
                }
                PrimaryButton { label: "disabled", disabled: true, onclick: move |_| {} }
                PrimaryButton {
                    label: "description",
                    description: "tooltip",
                    onclick: move |_| {},
                }

                p { "SecondaryButton" }
                SecondaryButton {
                    label: "secondary",
                    onclick: move |_| clicks.set(clicks() + 1),
                }
                SecondaryButton { label: "disabled", disabled: true, onclick: move |_| {} }

                p { "TertiaryButton" }
                TertiaryButton {
                    label: "tertiary",
                    onclick: move |_| clicks.set(clicks() + 1),
                }
                TertiaryButton { label: "disabled", disabled: true, onclick: move |_| {} }

                p { "clicks: {clicks}" }

                p { "InputField" }
                InputField {
                    label: "name",
                    value: name(),
                    placeholder: "type",
                    oninput: move |e: FormEvent| name.set(e.value()),
                }
                InputField {
                    label: "warning",
                    value: String::new(),
                    error: WarningAndError::Warning("warn".to_string()),
                }
                InputField {
                    label: "error",
                    value: String::new(),
                    error: WarningAndError::Error("error".to_string()),
                }
                InputField {
                    label: "disabled",
                    value: "locked".to_string(),
                    disabled: true,
                }

                p { "PasswordField" }
                PasswordField {
                    label: "password",
                    value: password(),
                    oninput: move |e: FormEvent| password.set(e.value()),
                }

                p { "InputFieldWithList" }
                InputFieldWithList::<2> {
                    label: "person",
                    value: person(),
                    list: people(),
                    oninput: move |e: FormEvent| person.set(e.value()),
                    onselect: move |i: usize| person.set(people()[i][0].clone()),
                }

                p { "CheckBox" }
                CheckBox {
                    label: "remember",
                    value: remember(),
                    onclick: move |_| remember.set(!remember()),
                }
                CheckBox {
                    label: "disabled",
                    value: true,
                    disabled: true,
                    onclick: move |_| {},
                }

                p { "ComboBox" }
                ComboBox {
                    label: "role",
                    value: role(),
                    list: role_names(),
                    onselect: move |i: usize| role.set(role_names().get(i).cloned()),
                }
                ComboBox {
                    label: "error",
                    value: None,
                    list: role_names(),
                    error: WarningAndError::Error("pick one".to_string()),
                    onselect: move |_| {},
                }
                ComboBox {
                    label: "disabled",
                    value: None,
                    list: role_names(),
                    disabled: true,
                    onselect: move |_| {},
                }

                p { "CardVisible" }
                CardLook {
                    Card {
                        p { "cardVisible content" }
                    }
                }

                p { "CardVisibleVisible" }
                CardLook {
                    Card {
                        p { "visible cardVisible content" }
                    }
                }

                p { "Overlay" }
                SecondaryButton {
                    label: "open overlay",
                    onclick: move |_| overlay_open.set(true),
                }

                p { "Stack" }
                Stack { gap: Size::Xs, align: Align::Start,
                    CardLook {
                        Card {
                            p { "stack a" }
                        }
                    }
                    CardLook {
                        Card {
                            p { "stack b" }
                        }
                    }
                }

                p { "Row" }
                Row { justify: Justify::Between, wrap: false,
                    CardLook {
                        Card {
                            p { "row a" }
                        }
                    }
                    CardLook {
                        Card {
                            p { "row b" }
                        }
                    }
                }

                p { "Cluster" }
                Cluster { justify: Justify::End,
                    SecondaryButton { label: "cancel", onclick: move |_| {} }
                    PrimaryButton { label: "save", onclick: move |_| {} }
                }

                p { "Split" }
                Split {
                    start: rsx! {
                        CardLook {
                            Card {
                                p { "start" }
                            }
                        }
                    },
                    end: rsx! {
                        CardLook {
                            Card {
                                p { "end" }
                            }
                        }
                    },
                }

                p { "Spacer" }
                Row {
                    CardLook {
                        Card {
                            p { "left" }
                        }
                    }
                    Spacer {}
                    CardLook {
                        Card {
                            p { "right" }
                        }
                    }
                }

                p { "Grid" }
                Grid { min: Size::Sm, gap: Size::Sm,
                    for i in 0..4 {
                        CardLook {
                            Card {
                                p { "cell {i}" }
                            }
                        }
                    }
                }

                p { "Sidebar" }
                Sidebar {
                    side: Side::Right,
                    width: Size::Sm,
                    sidebar: rsx! {
                        CardLook {
                            Card {
                                p { "sidebar" }
                            }
                        }
                    },
                    CardLook {
                        Card {
                            p { "main" }
                        }
                    }
                }

                p { "Scroll" }
                Scroll { max_height: Size::Xs,
                    for i in 0..8 {
                        p { "row {i}" }
                    }
                }

                p { "Center" }
                div { style: "height: 120px;",
                    Center {
                        CardLook {
                            Card {
                                p { "center" }
                            }
                        }
                    }
                }

                p { "Layer" }
                Layer {
                    CardLook {
                        Card {
                            p { "layer" }
                        }
                    }
                }

                p { "Layers" }
                Layers {
                    CardLook {
                        Card {
                            PrimaryButton { label: "bottom layer, largest" }
                        }
                    }
                    Overlay {
                        Center {
                            CardLook {
                                Card {
                                    p { "top layer" }
                                }
                            }
                        }
                    }
                }

                p { "Page" }
                p { "this whole list is inside a Page" }

                p { "Enums" }
                for s in [Size::Zero, Size::Xs, Size::Sm, Size::Md, Size::Lg, Size::Xl] {
                    Row { gap: Size::Sm,
                        p { "Size::{s:?}" }
                        Stack { gap: s,
                            CardLook {
                                Card {
                                    p { "a" }
                                }
                            }
                            CardLook {
                                Card {
                                    p { "b" }
                                }
                            }
                        }
                    }
                }
                p { "Align: Start, Center, End, Stretch. Justify: Start, Center, End, Between, Around." }
                p { "Side: Left, Right. Corner: TopLeft, TopRight, BottomLeft, BottomRight." }
                p { "WarningAndError: None, Warning, Error (shown above in InputField)." }
            }
        }

        if overlay_open() {
            Overlay { onclick: move |_| overlay_open.set(false),
                CardLook {
                    Card {
                        p { "click outside the cardVisible to close" }
                    }
                }
            }
        }

        p { "Pinned" }
        Pinned { corner: Corner::BottomRight,
            SecondaryButton { label: "pinned", onclick: move |_| clicks.set(clicks() + 1) }
        }
    }
}
