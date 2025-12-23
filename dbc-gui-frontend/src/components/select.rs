use std::fmt::Debug;

use dbc_gui_lib::{MessageIdType, SignalByteOrder, SignalValueType};
use yew::prelude::*;

pub trait Selectable: PartialEq + Debug {
    fn select_label(&self) -> String;
}

impl Selectable for MessageIdType {
    fn select_label(&self) -> String {
        match self {
            Self::Standard => String::from("Standard"),
            Self::Extended => String::from("Extended"),
        }
    }
}

impl Selectable for SignalValueType {
    fn select_label(&self) -> String {
        match self {
            Self::Signed => String::from("Signed"),
            Self::Unsigned => String::from("Unsigned"),
        }
    }
}

impl Selectable for SignalByteOrder {
    fn select_label(&self) -> String {
        match self {
            Self::LittleEndian => String::from("LE"),
            Self::BigEndian => String::from("BE"),
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct SelectProps<T>
where
    T: Selectable,
{
    pub options: Vec<T>,

    #[prop_or_default]
    pub maybe_selected_option: Option<T>,

    #[prop_or_default]
    pub on_input: Callback<InputEvent>,

    #[prop_or_default]
    pub class: Classes,
}

#[function_component]
pub fn Select<T>(
    SelectProps {
        options,
        maybe_selected_option,
        on_input,
        class,
    }: &SelectProps<T>,
) -> Html
where
    T: Selectable,
{
    html! {
        <select
            class={class.clone()}
            oninput={on_input}
        >
            {
                options.iter().map(|option| {
                    let value = format!("{:?}", option);
                    let selected = maybe_selected_option.as_ref().is_some_and(|selected_option| option == selected_option);

                    html! {
                        <option
                            value={value}
                            selected={selected}
                        >
                            { option.select_label() }
                        </option>
                    }
                }).collect::<Html>()
            }
        </select>
    }
}
