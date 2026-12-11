pub use dioxus;
pub use dioxus::prelude::*;
pub use interface::WarningAndError;
pub use layout::*;

macro_rules! export_style {
    ($name:ident) => {
        pub mod $name {
            pub use $name::Card;
            pub use $name::CardVisible;
            pub use $name::CheckBox;
            pub use $name::ComboBox;
            pub use $name::InputField;
            pub use $name::InputFieldWithList;
            pub use $name::Overlay;
            pub use $name::PasswordField;
            pub use $name::PrimaryButton;
            pub use $name::SecondaryButton;
            pub use $name::StyleInjector;
            pub use $name::TertiaryButton;
        }
    };
}

export_style!(style_simple);
