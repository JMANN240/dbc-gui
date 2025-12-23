use dbc_gui_lib::MessageInput;
use uuid::Uuid;
use yew::prelude::*;

use crate::components::message_row::MessageRow;

#[derive(Properties, PartialEq)]
pub struct MessagesContainerProps {
    pub message_inputs: Vec<MessageInput>,
    pub on_add_message: Callback<MouseEvent>,
    pub on_remove_message: Callback<MouseEvent>,
    pub on_name_input: Callback<(MessageInput, String)>,
    pub on_can_id_input: Callback<(MessageInput, String)>,
    pub on_priority_input: Callback<(MessageInput, String)>,
    pub on_pgn_input: Callback<(MessageInput, String)>,
    pub on_source_address_input: Callback<(MessageInput, String)>,
    pub on_size_input: Callback<(MessageInput, String)>,
    pub on_comment_input: Callback<(MessageInput, String)>,
    pub on_select: Callback<(MessageInput, MouseEvent)>,
    pub maybe_selected_message_input_id: Option<Uuid>,
}

#[function_component]
pub fn MessagesContainer(
    MessagesContainerProps {
        message_inputs,
        on_add_message,
        on_remove_message,
        on_name_input,
        on_can_id_input,
        on_priority_input,
        on_pgn_input,
        on_source_address_input,
        on_size_input,
        on_comment_input,
        on_select,
        maybe_selected_message_input_id,
    }: &MessagesContainerProps,
) -> Html {
    html! {
        <div class="border p-4 flex flex-col gap-4">
            <div class="flex gap-4 items-center">
                <h1>{ "Messages" }</h1>
                <button
                    class="px-2 py-1 text-white bg-blue-500 hover:bg-blue-600"
                    onclick={on_add_message}
                >
                    { "Add" }
                </button>
                <button
                    class="px-2 py-1 text-white bg-red-500 hover:bg-red-600"
                    onclick={on_remove_message}
                >
                    { "Remove" }
                </button>
            </div>
            <div class="grid grid-cols-[calc(var(--spacing)*4)_calc(var(--spacing)*80)_calc(var(--spacing)*24)_calc(var(--spacing)*16)_calc(var(--spacing)*16)_calc(var(--spacing)*32)_calc(var(--spacing)*16)_auto] gap-1">
                <div />
                <p>{ "Name" }</p>
                <p>{ "CAN ID" }</p>
                <p>{ "Priority" }</p>
                <p>{ "PGN" }</p>
                <p>{ "Source Address" }</p>
                <p>{ "Size" }</p>
                <p>{ "Comment" }</p>
                {
                    message_inputs.iter().map(|message_input| {
                        let message_input = message_input.clone();

                        let bind_string = {
                            let message_input = message_input.clone();

                            move |string| (message_input.clone(), string)
                        };

                        let bind_mouse_event = {
                            let message_input = message_input.clone();

                            move |mouse_event| (message_input.clone(), mouse_event)
                        };

                        let on_name_input = on_name_input.reform(bind_string.clone());
                        let on_can_id_input = on_can_id_input.reform(bind_string.clone());
                        let on_priority_input = on_priority_input.reform(bind_string.clone());
                        let on_pgn_input = on_pgn_input.reform(bind_string.clone());
                        let on_source_address_input = on_source_address_input.reform(bind_string.clone());
                        let on_size_input = on_size_input.reform(bind_string.clone());
                        let on_comment_input = on_comment_input.reform(bind_string);
                        let on_select = on_select.reform(bind_mouse_event);

                        let selected = maybe_selected_message_input_id.is_some_and(|selected_message_input_id| message_input.id == selected_message_input_id);

                        html! {
                            <MessageRow
                                key={message_input.id.to_string()}
                                message_input={ message_input.clone() }
                                on_name_input={ on_name_input }
                                on_can_id_input={ on_can_id_input }
                                on_priority_input={ on_priority_input }
                                on_pgn_input={ on_pgn_input }
                                on_source_address_input={ on_source_address_input }
                                on_size_input={ on_size_input }
                                on_comment_input={ on_comment_input }
                                on_select={ on_select }
                                selected={ selected }
                            />
                        }
                    }).collect::<Html>()
                }
            </div>
        </div>
    }
}
