use std::{collections::HashSet, str::FromStr};

use base64::{Engine, prelude::BASE64_STANDARD};
use can_dbc::{ByteOrder, Dbc, MessageId, ValueType};
use canutils_lib::{
    can::{can_db_id::CANDBID, can_id::CANID},
    j1939::{j1939_id::J1939ID, pdu::PDU, pgn::PGN},
};
use dbc_gui_lib::{MessageIdType, MessageInput, SignalByteOrder, SignalInput, SignalValueType};
use multiparse::Multiparse;
use uuid::Uuid;
use ux::{u3, u29};
use web_sys::{HtmlInputElement, console::log_1, wasm_bindgen::{JsCast, JsValue}};
use yew::prelude::*;

use crate::{
    components::{
        messages_container::MessagesContainer, preview::Preview,
        signals_container::SignalsContainer,
    },
    util::{MessageInputs, MessageInputsAction, SignalInputFactory},
};

#[function_component]
pub fn RootPage() -> Html {
    let message_inputs_reducer = use_reducer(|| MessageInputs {
        message_inputs: vec![MessageInput::default_with_signal_inputs(vec![
            SignalInput::default(),
        ])],
    });

    let maybe_selected_message_input_id_state =
        use_state(|| Some(message_inputs_reducer.message_inputs[0].id));
    let maybe_selected_signal_input_id_state =
        use_state(|| Some(message_inputs_reducer.message_inputs[0].signal_inputs[0].id));

    use_effect_with(message_inputs_reducer.clone(), {
        let maybe_selected_message_input_id_state = maybe_selected_message_input_id_state.clone();

        move |message_inputs_reducer| {
            let message_inputs = &message_inputs_reducer.message_inputs;

            if let Some(first_message_input) = message_inputs.first() {
                if let Some(selected_message_input_id) = *maybe_selected_message_input_id_state {
                    let message_input_ids = message_inputs
                        .iter()
                        .map(|message_input| message_input.id)
                        .collect::<HashSet<Uuid>>();

                    if !message_input_ids.contains(&selected_message_input_id) {
                        maybe_selected_message_input_id_state.set(None);
                    }
                } else {
                    maybe_selected_message_input_id_state.set(Some(first_message_input.id));
                }
            } else {
                maybe_selected_message_input_id_state.set(None);
            }
        }
    });

    let on_add_message = {
        let message_inputs_reducer = message_inputs_reducer.clone();

        Callback::from(move |_| {
            message_inputs_reducer.dispatch(MessageInputsAction::CreateMessageInput {
                new_message_input: MessageInput::default_with_signal_inputs(vec![
                    SignalInput::default(),
                ]),
            });
        })
    };

    let on_remove_message = {
        let message_inputs_reducer = message_inputs_reducer.clone();
        let maybe_selected_message_input_id_state = maybe_selected_message_input_id_state.clone();

        Callback::from(move |_| {
            if let Some(selected_message_input_id) = *maybe_selected_message_input_id_state {
                message_inputs_reducer.dispatch(MessageInputsAction::DeleteMessageInput {
                    id: selected_message_input_id,
                });
            }
        })
    };

    let on_message_name_input = {
        let message_inputs_reducer = message_inputs_reducer.clone();

        Callback::from(move |(message_input, value): (MessageInput, String)| {
            let new_message_input = MessageInput {
                name: value,
                ..message_input.clone()
            };

            message_inputs_reducer
                .dispatch(MessageInputsAction::UpdateMessageInput { new_message_input });
        })
    };

    let on_message_can_id_input = {
        let message_inputs_reducer = message_inputs_reducer.clone();

        Callback::from(move |(message_input, value): (MessageInput, String)| {
            let new_message_input = MessageInput {
                can_id: value,
                ..message_input.clone()
            };

            message_inputs_reducer
                .dispatch(MessageInputsAction::UpdateMessageInput { new_message_input });
        })
    };

    let on_message_priority_input = {
        let message_inputs_reducer = message_inputs_reducer.clone();

        Callback::from(move |(message_input, value): (MessageInput, String)| {
            let maybe_new_priority = value.multiparse().map(u3::new).ok();

            if let Some(new_priority) = maybe_new_priority {
                let can_id = CANID::Extended(u29::new(message_input.can_id.multiparse().unwrap()));
                let j1939_id = J1939ID::try_from(can_id).unwrap();
                let new_j1939_id = J1939ID::new(
                    new_priority,
                    j1939_id.get_pgn(),
                    j1939_id.get_source_address_raw(),
                );

                let new_message_input = MessageInput {
                    can_id: new_j1939_id.raw().to_string(),
                    ..message_input.clone()
                };

                message_inputs_reducer
                    .dispatch(MessageInputsAction::UpdateMessageInput { new_message_input });
            }
        })
    };

    let on_message_pgn_input = {
        let message_inputs_reducer = message_inputs_reducer.clone();

        Callback::from(move |(message_input, value): (MessageInput, String)| {
            let maybe_new_pgn = value.multiparse::<u16>().ok();

            if let Some(new_pgn) = maybe_new_pgn {
                let can_id = CANID::Extended(u29::new(message_input.can_id.multiparse().unwrap()));
                let j1939_id = J1939ID::try_from(can_id).unwrap();
                let new_j1939_id = J1939ID::new(
                    j1939_id.get_priority_raw(),
                    PGN::new(PDU::from(new_pgn)),
                    j1939_id.get_source_address_raw(),
                );

                let new_message_input = MessageInput {
                    can_id: new_j1939_id.raw().to_string(),
                    ..message_input.clone()
                };

                message_inputs_reducer
                    .dispatch(MessageInputsAction::UpdateMessageInput { new_message_input });
            }
        })
    };

    let on_message_source_address_input = {
        let message_inputs_reducer = message_inputs_reducer.clone();

        Callback::from(move |(message_input, value): (MessageInput, String)| {
            let maybe_new_source_address = value.multiparse::<u8>().ok();

            if let Some(new_source_address) = maybe_new_source_address {
                let can_id = CANID::Extended(u29::new(message_input.can_id.multiparse().unwrap()));
                let j1939_id = J1939ID::try_from(can_id).unwrap();
                let new_j1939_id = J1939ID::new(
                    j1939_id.get_priority_raw(),
                    j1939_id.get_pgn(),
                    new_source_address,
                );

                let new_message_input = MessageInput {
                    can_id: new_j1939_id.raw().to_string(),
                    ..message_input.clone()
                };

                message_inputs_reducer
                    .dispatch(MessageInputsAction::UpdateMessageInput { new_message_input });
            }
        })
    };

    let on_message_size_input = {
        let message_inputs_reducer = message_inputs_reducer.clone();

        Callback::from(move |(message_input, value): (MessageInput, String)| {
            let new_message_input = MessageInput {
                size: value,
                ..message_input.clone()
            };

            message_inputs_reducer
                .dispatch(MessageInputsAction::UpdateMessageInput { new_message_input });
        })
    };

    let on_message_comment_input = {
        let message_inputs_reducer = message_inputs_reducer.clone();

        Callback::from(move |(message_input, value): (MessageInput, String)| {
            let new_message_input = MessageInput {
                comment: value,
                ..message_input.clone()
            };

            message_inputs_reducer
                .dispatch(MessageInputsAction::UpdateMessageInput { new_message_input });
        })
    };

    let on_message_select = {
        let maybe_selected_message_input_id_state = maybe_selected_message_input_id_state.clone();
        let maybe_selected_signal_input_id_state = maybe_selected_signal_input_id_state.clone();

        Callback::from(move |(message_input, _): (MessageInput, MouseEvent)| {
            maybe_selected_message_input_id_state.set(Some(message_input.id));
            maybe_selected_signal_input_id_state.set(
                message_input
                    .signal_inputs
                    .first()
                    .map(|signal_input| signal_input.id),
            );
        })
    };

    let handle_file_change = {
        let message_inputs_reducer = message_inputs_reducer.clone();

        Callback::from(move |event: Event| {
            if let Some(file_input) = event
                .target()
                .and_then(|target| target.dyn_into::<HtmlInputElement>().ok())
                && let Some(files) = file_input.files()
                && let Some(file) = files.item(0)
            {
                let message_inputs_reducer = message_inputs_reducer.clone();

                wasm_bindgen_futures::spawn_local(async move {
                    if let Some(file_text) = wasm_bindgen_futures::JsFuture::from(file.text())
                        .await
                        .unwrap()
                        .as_string()
                    {
                        let dbc = Dbc::try_from(file_text.as_str()).unwrap();

                        let mut new_message_inputs = Vec::new();

                        for message in dbc.messages.iter() {
                            let can_id = CANID::from(CANDBID::Extended(message.id.raw()));
                            let can_id_string = match can_id {
                                CANID::Extended(value) => value.to_string(),
                                CANID::Standard(value) => value.to_string(),
                            };

                            new_message_inputs.push(MessageInput {
                                id: Uuid::new_v4(),
                                name: message.name.clone(),
                                can_id: can_id_string,
                                type_: match message.id {
                                    MessageId::Extended(_) => MessageIdType::Extended,
                                    MessageId::Standard(_) => MessageIdType::Standard,
                                },
                                size: message.size.to_string(),
                                comment: dbc
                                    .message_comment(message.id)
                                    .unwrap_or_default()
                                    .to_string(),
                                signal_inputs: message
                                    .signals
                                    .iter()
                                    .map(|signal| SignalInput {
                                        id: Uuid::new_v4(),
                                        name: signal.name.clone(),
                                        start_bit: signal.start_bit.to_string(),
                                        size: signal.size.to_string(),
                                        byte_order: match signal.byte_order {
                                            ByteOrder::LittleEndian => {
                                                SignalByteOrder::LittleEndian
                                            }
                                            ByteOrder::BigEndian => SignalByteOrder::BigEndian,
                                        },
                                        value_type: match signal.value_type {
                                            ValueType::Signed => SignalValueType::Signed,
                                            ValueType::Unsigned => SignalValueType::Unsigned,
                                        },
                                        factor: signal.factor.to_string(),
                                        offset: signal.offset.to_string(),
                                        min: signal.min.to_string(),
                                        max: signal.max.to_string(),
                                        unit: signal.unit.clone(),
                                        comment: dbc
                                            .signal_comment(message.id, signal.name.as_str())
                                            .unwrap_or_default()
                                            .to_string(),
                                    })
                                    .collect::<Vec<SignalInput>>(),
                            });
                        }

                        message_inputs_reducer
                            .dispatch(MessageInputsAction::Set { new_message_inputs });
                    }
                });
            }
        })
    };

    html! {
        <main class="p-4 flex flex-col gap-4">
            <div class="flex gap-4">
                <input
                    id="upload"
                    type="file"
                    class="hidden"
                    accept=".dbc"
                    onchange={handle_file_change}
                />
                <label
                    for="upload"
                    class="text-white bg-blue-500 hover:bg-blue-600 px-2 py-1 duration-200"
                >
                    { "Upload" }
                </label>
                <a
                    class="text-white bg-blue-500 hover:bg-blue-600 px-2 py-1 duration-200"
                    href={format!(
                        "data:text/plain;base64,{}",
                        BASE64_STANDARD.encode("Hello")
                    )}
                    download="file.dbc"
                >
                    { "Download" }
                </a>
            </div>
            <MessagesContainer
                message_inputs={message_inputs_reducer.message_inputs.clone()}
                on_add_message={on_add_message}
                on_remove_message={on_remove_message}
                on_name_input={on_message_name_input}
                on_can_id_input={on_message_can_id_input}
                on_priority_input={on_message_priority_input}
                on_pgn_input={on_message_pgn_input}
                on_source_address_input={on_message_source_address_input}
                on_size_input={on_message_size_input}
                on_comment_input={on_message_comment_input}
                on_select={on_message_select}
                maybe_selected_message_input_id={(*maybe_selected_message_input_id_state).clone()}
            />
            {
                if let Some(selected_message_input_id) = *maybe_selected_message_input_id_state && let Some(selected_message_input) = message_inputs_reducer.message_inputs.iter().find(|message_input| message_input.id == selected_message_input_id) {
                    let on_new_signal = {
                        let message_inputs_reducer = message_inputs_reducer.clone();

                        Callback::from(move |_| {
                            message_inputs_reducer.dispatch(MessageInputsAction::CreateSignalInput {
                                message_input_id: selected_message_input_id,
                                new_signal_input: SignalInput::default(),
                            });
                        })
                    };

                    let signal_input_factory = SignalInputFactory::new(
                        message_inputs_reducer.clone(),
                        selected_message_input_id,
                    );

                    let on_signal_type_input = signal_input_factory.signal_input(
                        |new_signal_input, value| {
                            if let Some(signal_value_type) = SignalValueType::from_str(&value).ok() {
                                new_signal_input.value_type = signal_value_type;
                            }
                        }
                    );

                    let on_signal_order_input = signal_input_factory.signal_input(
                        |new_signal_input, value| {
                            log_1(&JsValue::from(&value));
                            if let Some(signal_byte_order) = SignalByteOrder::from_str(&value).ok() {
                                new_signal_input.byte_order = signal_byte_order;
                            }
                        }
                    );

                    let on_signal_select = {
                        let maybe_selected_signal_input_id_state = maybe_selected_signal_input_id_state.clone();

                        Callback::from(move |(signal_input, _): (SignalInput, MouseEvent)| {
                            maybe_selected_signal_input_id_state.set(Some(signal_input.id));
                        })
                    };

                    html! {
                        <SignalsContainer
                            message_input={ selected_message_input.clone() }
                            on_new_signal={ on_new_signal }
                            on_name_input={ signal_input_factory.signal_input(|new_signal_input, value| new_signal_input.name = value) }
                            on_type_input={ on_signal_type_input }
                            on_order_input={ on_signal_order_input }
                            on_start_input={ signal_input_factory.signal_input(|new_signal_input, value| new_signal_input.start_bit = value) }
                            on_length_input={ signal_input_factory.signal_input(|new_signal_input, value| new_signal_input.size = value) }
                            on_factor_input={ signal_input_factory.signal_input(|new_signal_input, value| new_signal_input.factor = value) }
                            on_offset_input={ signal_input_factory.signal_input(|new_signal_input, value| new_signal_input.offset = value) }
                            on_min_input={ signal_input_factory.signal_input(|new_signal_input, value| new_signal_input.min = value) }
                            on_max_input={ signal_input_factory.signal_input(|new_signal_input, value| new_signal_input.max = value) }
                            on_unit_input={ signal_input_factory.signal_input(|new_signal_input, value| new_signal_input.unit = value) }
                            on_comment_input={ signal_input_factory.signal_input(|new_signal_input, value| new_signal_input.comment = value) }
                            on_select={ on_signal_select }
                            maybe_selected_signal_input_id={(*maybe_selected_signal_input_id_state).clone()}
                        />
                    }
                } else {
                    html! {

                    }
                }
            }
            <Preview
                message_inputs={message_inputs_reducer.message_inputs.clone()}
                maybe_selected_message_input_id={(*maybe_selected_message_input_id_state).clone()}
                maybe_selected_signal_input_id={(*maybe_selected_signal_input_id_state).clone()}
            />
        </main>
    }
}
