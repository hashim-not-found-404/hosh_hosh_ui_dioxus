use hosh_hosh_ui_dioxus::dioxus::launch;
use hosh_hosh_ui_dioxus::style_simple::*;
use hosh_hosh_ui_dioxus::*;

fn main() {
    launch(App);
}

// #[component]
// fn App() -> Element {
//     let mut name = use_signal(|| String::from("Hashem"));
//     let mut list_input = use_signal(|| String::new());
//     let mut check1 = use_signal(|| false);
//     let mut check2 = use_signal(|| true);
//
//     let mut choice = use_signal(|| None::<String>);
//     let role_list = vec![
//         "Admin".to_string(),
//         "Editor".to_string(),
//         "Viewer".to_string(),
//     ];
//     let options = vec![
//         "Option A".to_string(),
//         "Option B".to_string(),
//         "Option C".to_string(),
//     ];
//     let combo_val = use_signal(|| Some("Option B".to_string()));
//
//     let mut password = use_signal(|| String::new());
//
//     let list = vec![
//         ["Rust".to_string(), "Web".to_string()],
//         ["Dioxus".to_string(), "UI".to_string()],
//     ];
//
//     rsx! {
//         StyleInjector {}
//
//         div { style: "
//                 background:
//                     radial-gradient(circle at 20% 20%, color-mix(in srgb, var(--brand) 18%, transparent), transparent 45%),
//                     radial-gradient(circle at 80% 70%, color-mix(in srgb, var(--brand) 12%, transparent), transparent 50%),
//                     var(--on-brand);
//                 inset:                   0;
//                 z-index:                 -1;
//
//
//                 display: flex;
//                 flex-direction: column;
//                 align-items: stretch;
//                 justify-content: center;
//                 gap: 24px;
//                 padding: 32px;
//                 max-width: 400px;
//                 margin: 0 auto;
//             ",
//
//             h2 { style: "margin: 0; color: #fff; font-family: var(--font-mono);", "Buttons" }
//             div { style: "display: flex; gap: 12px; flex-wrap: wrap;",
//                 PrimaryButton {
//                     label: "Primary",
//                     onclick: move |_| {},
//                     description: "my tooltip",
//                 }
//                 PrimaryButton {
//                     label: "Disabled",
//                     disabled: true,
//                     onclick: move |_| {},
//                     description: "my tooltip",
//                 }
//
//                 SecondaryButton {
//                     label: "Secondary",
//                     onclick: move |_| {},
//                     description: "my tooltip",
//                 }
//                 SecondaryButton {
//                     label: "Disabled",
//                     disabled: true,
//                     onclick: move |_| {},
//                     description: "my tooltip",
//                 }
//
//                 TertiaryButton {
//                     label: "Tertiary",
//                     onclick: move |_| {},
//                     description: "my tooltip",
//                 }
//                 TertiaryButton {
//                     label: "Disabled",
//                     disabled: true,
//                     onclick: move |_| {},
//                     description: "my tooltip",
//                 }
//             }
//
//             h2 { style: "margin: 0; color: #fff; font-family: var(--font-mono);", "Input Field" }
//             InputField {
//                 label: "Username",
//                 value: name(),
//                 description: "my tooltip",
//                 placeholder: "Enter username",
//                 oninput: move |e: Event<FormData>| name.set(e.value()),
//             }
//             InputField {
//                 label: "Disabled Input",
//                 value: "Cannot edit".to_string(),
//                 description: "my tooltip",
//                 placeholder: "Disabled",
//                 disabled: true,
//                 oninput: move |_| {},
//             }
//             InputField {
//                 label: "With Error",
//                 value: name(),
//                 description: "my tooltip",
//                 placeholder: "Error state",
//                 error: WarningAndError::Error("This field is invalid".to_string()),
//                 oninput: move |e: Event<FormData>| name.set(e.value()),
//             }
//             InputField {
//                 label: "With Error",
//                 value: name(),
//                 description: "my tooltip",
//                 placeholder: "Error state",
//                 error: WarningAndError::Warning("This field is maybe invalid".to_string()),
//                 oninput: move |e: Event<FormData>| name.set(e.value()),
//             }
//
//             PasswordField {
//                 value: password(),
//                 label: "Password",
//                 placeholder: "Enter your password",
//                 description: "At least 8 characters",
//                 oninput: move |e: FormEvent| password.set(e.value()),
//             }
//
//             h2 { style: "margin: 0; color: #fff; font-family: var(--font-mono);",
//                 "Input Field With List"
//             }
//             InputFieldWithList::<2> {
//                 label: "Tags",
//                 value: list_input(),
//                 description: "my tooltip",
//                 placeholder: "Add tag",
//                 list: list.clone(),
//                 oninput: move |e: Event<FormData>| list_input.set(e.value()),
//                 onselect: move |e: usize| list_input.set(list[e][0].clone()),
//             }
//             InputFieldWithList::<1> {
//                 label: "Disabled List",
//                 value: "".to_string(),
//                 description: "my tooltip",
//                 placeholder: "Disabled",
//                 list: vec![["Item".to_string()]],
//                 disabled: true,
//                 oninput: move |_| {},
//             }
//
//             h2 { style: "margin: 0; color: #fff; font-family: var(--font-mono);", "Checkboxes" }
//             div { style: "display: flex; flex-direction: column; gap: 12px;",
//                 CheckBox {
//                     label: "Unchecked",
//                     description: "my tooltip",
//                     value: check1(),
//                     onclick: move |_| check1.toggle(),
//                 }
//                 CheckBox {
//                     label: "Checked",
//                     description: "my tooltip",
//                     value: check2(),
//                     onclick: move |_| check2.toggle(),
//                 }
//                 CheckBox {
//                     label: "Disabled",
//                     description: "my tooltip",
//                     value: true,
//                     disabled: true,
//                     onclick: move |_| {},
//                 }
//             }
//
//             h2 { style: "margin: 0; color: #fff; font-family: var(--font-mono);", "ComboBox" }
//             ComboBox {
//                 label: "Role",
//                 description: "my tooltip",
//                 value: choice(),
//                 list: role_list.clone(),
//                 onselect: move |i: usize| choice.set(role_list.get(i).cloned()),
//             }
//             ComboBox {
//                 label: "Select Option",
//                 description: "my tooltip",
//                 value: combo_val(),
//                 list: options.clone(),
//             }
//             ComboBox {
//                 label: "Select Option",
//                 description: "my tooltip",
//                 value: None,
//                 list: options.clone(),
//             }
//             ComboBox {
//                 label: "Disabled Combo",
//                 description: "my tooltip",
//                 value: Some("Only One".to_string()),
//                 list: vec!["Only One".to_string()],
//                 disabled: true,
//             }
//
//             Card {
//                 div { style: "
//                     display: flex;
//                     flex-direction: column;
//                     align-items: stretch;
//                     justify-content: center;
//                     gap: 24px;
//                     max-width: 400px;
//                     margin: 0 auto;
//                 ",
//                     CheckBox {
//                         label: "Unchecked",
//                         description: "my tooltip",
//                         value: check1(),
//                         onclick: move |_| check1.toggle(),
//                     }
//                     PrimaryButton {
//                         label: "Primary",
//                         onclick: move |_| {},
//                         description: "my tooltip",
//                     }
//                     SecondaryButton {
//                         label: "Disabled",
//                         onclick: move |_| {},
//                         description: "my tooltip",
//                     }
//                     TertiaryButton {
//                         label: "Tertiary",
//                         onclick: move |_| {},
//                         description: "my tooltip",
//                     }
//                     ComboBox {
//                         label: "Select Option",
//                         description: "my tooltip",
//                         value: combo_val(),
//                         list: options.clone(),
//                     }
//                 }
//
//                 Overlay {
//                     div { style: "
//                             padding: 50px;
//                             height:                  100%;
//                             width:                   100%;
//                             display: flex;
//                             flex-direction: column;
//                             align-items: center;
//                             justify-content: center;
//                         ",
//                         Card {
//                             div { style: "
//                                     display: flex;
//                                     flex-direction: column;
//                                     align-items: center;
//                                     justify-content: center;
//                                     gap: 24px;
//                                     max-width: 400px;
//                                     margin: 0;
//                                 ",
//                                 PrimaryButton {
//                                     label: "Primary",
//                                     onclick: move |_| {},
//                                     description: "my tooltip",
//                                 }
//                                 ComboBox {
//                                     label: "Select Option",
//                                     description: "my tooltip",
//                                     value: combo_val(),
//                                     list: options.clone(),
//                                 }
//                             }
//                         }
//                     }
//                 }
//             }
//         }
//     }
// }

const DEMO: Asset = asset!("assets/demo.css");

#[component]
fn App() -> Element {
    rsx! {
        LayoutInjector {}
        Stylesheet { href: DEMO }

        Section { title: "Stack  (gap, align)",
            Stack { gap: Size::Sm,
                Tile { label: "one" }
                Tile { label: "two" }
                Tile { label: "three" }
            }
        }

        Section { title: "Row  (justify, wrap)",
            Row { justify: Justify::Between,
                Tile { label: "left" }
                Tile { label: "right" }
            }
            Row { wrap: false,
                Tile { label: "no wrap 1" }
                Tile { label: "no wrap 2" }
                Tile { label: "no wrap 3" }
                Tile { label: "no wrap 4" }
            }
        }

        Section { title: "Cluster",
            Cluster {
                Tile { label: "Save" }
                Tile { label: "Cancel" }
                Tile { label: "Delete" }
            }
        }

        Section { title: "Split",
            Split {
                start: rsx! {
                    Tile { label: "title" }
                },
                end: rsx! {
                    Tile { label: "actions" }
                },
            }
        }

        Section { title: "Grid  (min column width)",
            Grid { min: Size::Sm,
                for i in 0..6 {
                    Tile { label: format!("cell {i}") }
                }
            }
        }

        Section { title: "Page  (narrow)",
            Page { width: PageWidth::Narrow,
                Tile { label: "content limited to 640px" }
            }
        }

        Section { title: "Sidebar  (left, then right)",
            div { class: "demo-box",
                Sidebar {
                    sidebar: rsx! {
                        Tile { label: "sidebar" }
                    },
                    Tile { label: "main content" }
                }
            }
            div { class: "demo-box",
                Sidebar {
                    side: Side::Right,
                    width: Size::Sm,
                    sidebar: rsx! {
                        Tile { label: "sidebar" }
                    },
                    Tile { label: "main content" }
                }
            }
        }

        Section { title: "Center",
            div { class: "demo-box",
                Center {
                    Tile { label: "centered" }
                }
            }
        }

        Section { title: "Spacer",
            Row {
                Tile { label: "left" }
                Spacer {}
                Tile { label: "right" }
            }
        }

        Section { title: "Scroll  (max height)",
            Scroll { max_height: Size::Sm,
                for i in 0..20 {
                    Tile { label: format!("row {i}") }
                }
            }
        }

        Section { title: "Layer  (badge in the corner)",
            Layer {
                div { class: "demo-box",
                    Tile { label: "layer" }
                    span { class: "demo-badge", "3" }
                }
            }
        }

        Pinned { corner: Corner::BottomRight,
            Tile { label: "pinned" }
        }
    }
}

#[component]
fn Section(title: String, children: Element) -> Element {
    rsx! {
        section { class: "demo",
            h2 { class: "demo__title", "{title}" }
            {children}
        }
    }
}

#[component]
fn Tile(label: String) -> Element {
    rsx! {
        div { class: "demo-tile", "{label}" }
    }
}
