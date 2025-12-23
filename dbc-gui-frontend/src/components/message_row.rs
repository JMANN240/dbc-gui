use canutils_lib::{can::can_id::CANID, j1939::j1939_id::J1939ID};
use dbc_gui_lib::MessageInput;
use multiparse::Multiparse;
use ux::u29;
use yew::prelude::*;

use crate::util::rebind_extracted_input_value;



#[derive(Properties, PartialEq)]
pub struct MessageRowProps {
    pub message_input: MessageInput,
    pub on_name_input: Callback<String>,
    pub on_can_id_input: Callback<String>,
    pub on_priority_input: Callback<String>,
    pub on_pgn_input: Callback<String>,
    pub on_source_address_input: Callback<String>,
    pub on_size_input: Callback<String>,
    pub on_comment_input: Callback<String>,
    pub on_select: Callback<MouseEvent>,
    pub selected: bool,
}

#[function_component]
pub fn MessageRow(
    MessageRowProps {
        message_input,
        on_name_input,
        on_can_id_input,
        on_priority_input,
        on_pgn_input,
        on_source_address_input,
        on_size_input,
        on_comment_input,
        on_select,
        selected,
    }: &MessageRowProps,
) -> Html {
    let maybe_can_id_raw_u32 = message_input.can_id.multiparse::<u32>().ok();
    let maybe_can_id_raw_u29 =
        maybe_can_id_raw_u32.and_then(|can_id_raw_u32| u29::try_from(can_id_raw_u32).ok());
    let maybe_can_id = maybe_can_id_raw_u29.map(|can_id_raw_u29| CANID::Extended(can_id_raw_u29));
    let maybe_j1939_id = maybe_can_id.and_then(|can_id| J1939ID::try_from(can_id).ok());

    let name_input_valid = (1..=32).contains(&message_input.name.len());
    let can_id_input_valid = maybe_j1939_id.is_some();
    let comment_input_valid = (0..=255).contains(&message_input.comment.len());

    html! {
        <>
            <button
                class={classes!("outline", "outline-black", "border", "border-white", "w-4", "h-4", "self-center", "rounded-full", selected.then_some(classes!("bg-blue-500")), (!selected).then_some("hover:bg-blue-100"), "duration-200")}
                onclick={ on_select }
            />
            <input
                class={ input_classes(name_input_valid) }
                type="text"
                maxlength="32"
                value={ message_input.name.clone() }
                oninput={ rebind_extracted_input_value(on_name_input.clone()) }
            />
            <input
                class={ input_classes(can_id_input_valid) }
                type="text"
                value={ message_input.can_id.clone() }
                oninput={ rebind_extracted_input_value(on_can_id_input.clone()) }
            />
            <input
                class="border px-1"
                type="text"
                value={ maybe_j1939_id.map(|j1939_id| j1939_id.get_priority_raw().to_string()) }
                oninput={ rebind_extracted_input_value(on_priority_input.clone()) }
            />
            <input
                class="border px-1"
                type="text"
                value={ maybe_j1939_id.map(|j1939_id| format!("{:#X}", j1939_id.get_pgn().raw())) }
                oninput={ rebind_extracted_input_value(on_pgn_input.clone()) }
            />
            <input
                class="border px-1"
                type="text"
                value={ maybe_j1939_id.map(|j1939_id| format!("{:#X}", j1939_id.get_source_address_raw())) }
                oninput={ rebind_extracted_input_value(on_source_address_input.clone()) }
            />
            <input
                class="border px-1"
                type="number"
                min="1"
                step="1"
                value={ message_input.size.to_string() }
                oninput={ rebind_extracted_input_value(on_size_input.clone()) }
            />
            <input
                class={ input_classes(comment_input_valid) }
                type="text"
                maxlength="255"
                value={ message_input.comment.clone() }
                oninput={ rebind_extracted_input_value(on_comment_input.clone()) }
            />
        </>
    }
}

fn input_classes(valid: bool) -> Classes {
    classes!("border", "px-1", (!valid).then_some("border-red-500"))
}
