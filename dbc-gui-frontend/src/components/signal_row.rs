use dbc_gui_lib::{SignalByteOrder, SignalInput, SignalValueType};
use yew::prelude::*;

use crate::{components::select::Select, util::{rebind_extracted_input_value, rebind_extracted_select_value}};

#[derive(Properties, PartialEq)]
pub struct SignalRowProps {
    pub signal_input: SignalInput,
    pub on_name_input: Callback<String>,
    pub on_type_input: Callback<String>,
    pub on_order_input: Callback<String>,
    pub on_start_input: Callback<String>,
    pub on_length_input: Callback<String>,
    pub on_factor_input: Callback<String>,
    pub on_offset_input: Callback<String>,
    pub on_min_input: Callback<String>,
    pub on_max_input: Callback<String>,
    pub on_unit_input: Callback<String>,
    pub on_comment_input: Callback<String>,
    pub on_select: Callback<MouseEvent>,
    pub selected: bool,
}

#[function_component]
pub fn SignalRow(
    SignalRowProps {
        signal_input,
        on_name_input,
        on_type_input,
        on_order_input,
        on_start_input,
        on_length_input,
        on_factor_input,
        on_offset_input,
        on_min_input,
        on_max_input,
        on_unit_input,
        on_comment_input,
        on_select,
        selected,
    }: &SignalRowProps,
) -> Html {
    let signal_value_type_options = vec![
        SignalValueType::Unsigned,
        SignalValueType::Signed,
    ];

    let signal_byte_order_options = vec![
        SignalByteOrder::LittleEndian,
        SignalByteOrder::BigEndian,
    ];

    html! {
        <>
            <button
                class={classes!("border", "w-4", "h-4", "self-center", "rounded-full", selected.then_some("bg-blue-500"), (!selected).then_some("hover:bg-blue-100"), "duration-200")}
                onclick={ on_select }
            />
            <input
                class="border px-1"
                type="text"
                maxlength="32"
                value={ signal_input.name.clone() }
                oninput={ rebind_extracted_input_value(on_name_input.clone()) }
            />
            <Select<SignalValueType>
                options={signal_value_type_options}
                maybe_selected_option={Some(SignalValueType::Unsigned)}
                on_input={ rebind_extracted_select_value(on_type_input.clone()) }
                class="border px-1"
            />
            <Select<SignalByteOrder>
                options={signal_byte_order_options}
                maybe_selected_option={Some(SignalByteOrder::LittleEndian)}
                on_input={ rebind_extracted_select_value(on_order_input.clone()) }
                class="border px-1"
            />
            <input
                class="border px-1"
                type="number"
                min="0"
                step="1"
                max="63"
                value={ signal_input.start_bit.clone() }
                oninput={ rebind_extracted_input_value(on_start_input.clone()) }
            />
            <input
                class="border px-1"
                type="number"
                min="1"
                step="1"
                max="64"
                value={ signal_input.size.clone() }
                oninput={ rebind_extracted_input_value(on_length_input.clone()) }
            />
            <input
                class="border px-1"
                type="number"
                step="any"
                value={ signal_input.factor.clone() }
                oninput={ rebind_extracted_input_value(on_factor_input.clone()) }
            />
            <input
                class="border px-1"
                type="number"
                step="any"
                value={ signal_input.offset.clone() }
                oninput={ rebind_extracted_input_value(on_offset_input.clone()) }
            />
            <input
                class="border px-1"
                type="number"
                step="any"
                value={ signal_input.min.clone() }
                oninput={ rebind_extracted_input_value(on_min_input.clone()) }
            />
            <input
                class="border px-1"
                type="number"
                step="any"
                value={ signal_input.max.clone() }
                oninput={ rebind_extracted_input_value(on_max_input.clone()) }
            />
            <input
                class="border px-1"
                type="text"
                value={ signal_input.unit.clone() }
                oninput={ rebind_extracted_input_value(on_unit_input.clone()) }
            />
            <input
                class="border px-1"
                type="text"
                maxlength="255"
                value={ signal_input.comment.clone() }
                oninput={ rebind_extracted_input_value(on_comment_input.clone()) }
            />
        </>
    }
}
