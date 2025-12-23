use dbc_gui_lib::{MessageInput, SignalInput};
use uuid::Uuid;
use yew::prelude::*;

use crate::components::signal_row::SignalRow;

#[derive(Properties, PartialEq)]
pub struct SignalsContainerProps {
    pub message_input: MessageInput,
    pub on_new_signal: Callback<MouseEvent>,
    pub on_name_input: Callback<(SignalInput, String)>,
    pub on_type_input: Callback<(SignalInput, String)>,
    pub on_order_input: Callback<(SignalInput, String)>,
    pub on_start_input: Callback<(SignalInput, String)>,
    pub on_length_input: Callback<(SignalInput, String)>,
    pub on_factor_input: Callback<(SignalInput, String)>,
    pub on_offset_input: Callback<(SignalInput, String)>,
    pub on_min_input: Callback<(SignalInput, String)>,
    pub on_max_input: Callback<(SignalInput, String)>,
    pub on_unit_input: Callback<(SignalInput, String)>,
    pub on_comment_input: Callback<(SignalInput, String)>,
    pub on_select: Callback<(SignalInput, MouseEvent)>,
    pub maybe_selected_signal_input_id: Option<Uuid>,
}

#[function_component]
pub fn SignalsContainer(
    SignalsContainerProps {
        message_input,
        on_new_signal,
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
        maybe_selected_signal_input_id,
    }: &SignalsContainerProps,
) -> Html {
    html! {
        <div class="border p-4 flex flex-col gap-4">
            <div class="flex gap-4">
                <h1>{ "Signals" }</h1>
                <button
                    class="px-2 py-1 text-white bg-blue-500 hover:bg-blue-600"
                    onclick={on_new_signal}
                >
                    { "Add" }
                </button>
            </div>
            <div class="grid grid-cols-[calc(var(--spacing)*4)_calc(var(--spacing)*80)_calc(var(--spacing)*24)_calc(var(--spacing)*16)_calc(var(--spacing)*16)_calc(var(--spacing)*16)_calc(var(--spacing)*24)_calc(var(--spacing)*24)_calc(var(--spacing)*24)_calc(var(--spacing)*24)_calc(var(--spacing)*32)_auto] gap-1">
                <div />
                <p>{ "Name" }</p>
                <p>{ "Type" }</p>
                <p>{ "Order" }</p>
                <p>{ "Start" }</p>
                <p>{ "Length" }</p>
                <p>{ "Factor" }</p>
                <p>{ "Offset" }</p>
                <p>{ "Min" }</p>
                <p>{ "Max" }</p>
                <p>{ "Unit" }</p>
                <p>{ "Comment" }</p>
                {
                    message_input.signal_inputs.iter().map(|signal_input| {
                        let signal_input = signal_input.clone();

                        let bind_string = {
                            let signal_input = signal_input.clone();

                            move |string| (signal_input.clone(), string)
                        };

                        let bind_mouse_event = {
                            let signal_input = signal_input.clone();

                            move |mouse_event| (signal_input.clone(), mouse_event)
                        };

                        let on_name_input = on_name_input.reform(bind_string.clone());
                        let on_type_input = on_type_input.reform(bind_string.clone());
                        let on_order_input = on_order_input.reform(bind_string.clone());
                        let on_start_input = on_start_input.reform(bind_string.clone());
                        let on_length_input = on_length_input.reform(bind_string.clone());
                        let on_factor_input = on_factor_input.reform(bind_string.clone());
                        let on_offset_input = on_offset_input.reform(bind_string.clone());
                        let on_min_input = on_min_input.reform(bind_string.clone());
                        let on_max_input = on_max_input.reform(bind_string.clone());
                        let on_unit_input = on_unit_input.reform(bind_string.clone());
                        let on_comment_input = on_comment_input.reform(bind_string);
                        let on_select = on_select.reform(bind_mouse_event);

                        let selected = maybe_selected_signal_input_id.is_some_and(|selected_signal_input_id| signal_input.id == selected_signal_input_id);

                        html! {
                            <SignalRow
                                key={signal_input.id.to_string()}
                                signal_input={ signal_input.clone() }
                                on_name_input={ on_name_input }
                                on_type_input={ on_type_input }
                                on_order_input={ on_order_input }
                                on_start_input={ on_start_input }
                                on_length_input={ on_length_input }
                                on_factor_input={ on_factor_input }
                                on_offset_input={ on_offset_input }
                                on_min_input={ on_min_input }
                                on_max_input={ on_max_input }
                                on_unit_input={ on_unit_input }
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
