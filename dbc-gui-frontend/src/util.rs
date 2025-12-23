use std::rc::Rc;

use dbc_gui_lib::{MessageInput, SignalInput};
use uuid::Uuid;
use web_sys::{HtmlInputElement, HtmlSelectElement, wasm_bindgen::JsCast};
use yew::prelude::*;

pub fn button_classes() -> Classes {
    classes!("border", "px-2", "py-1")
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MessageInputs {
    pub message_inputs: Vec<MessageInput>,
}

pub enum MessageInputsAction {
    Set {
        new_message_inputs: Vec<MessageInput>,
    },
    CreateMessageInput {
        new_message_input: MessageInput,
    },
    CreateSignalInput {
        message_input_id: Uuid,
        new_signal_input: SignalInput,
    },
    UpdateMessageInput {
        new_message_input: MessageInput,
    },
    UpdateSignalInput {
        message_input_id: Uuid,
        new_signal_input: SignalInput,
    },
    DeleteMessageInput {
        id: Uuid,
    },
    DeleteSignalInput {
        message_input_id: Uuid,
        id: Uuid,
    },
}

impl Reducible for MessageInputs {
    /// Reducer Action Type
    type Action = MessageInputsAction;

    /// Reducer Function
    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut new_message_inputs = self.message_inputs.clone();

        match action {
            MessageInputsAction::Set {
                new_message_inputs: given_new_message_inputs,
            } => {
                new_message_inputs = given_new_message_inputs;
            }
            MessageInputsAction::CreateMessageInput { new_message_input } => {
                new_message_inputs.push(new_message_input);
            }
            MessageInputsAction::CreateSignalInput {
                message_input_id,
                new_signal_input,
            } => {
                if let Some(message_input) = new_message_inputs
                    .iter_mut()
                    .find(|message_input| message_input.id == message_input_id)
                {
                    message_input.signal_inputs.push(new_signal_input);
                }
            }
            MessageInputsAction::UpdateMessageInput { new_message_input } => {
                if let Some(message_input) = new_message_inputs
                    .iter_mut()
                    .find(|message_input| message_input.id == new_message_input.id)
                {
                    *message_input = new_message_input;
                }
            }
            MessageInputsAction::UpdateSignalInput {
                message_input_id,
                new_signal_input,
            } => {
                if let Some(message_input) = new_message_inputs
                    .iter_mut()
                    .find(|message_input| message_input.id == message_input_id)
                {
                    if let Some(signal_input) = message_input
                        .signal_inputs
                        .iter_mut()
                        .find(|signal_input| signal_input.id == new_signal_input.id)
                    {
                        *signal_input = new_signal_input;
                    }
                }
            }
            MessageInputsAction::DeleteMessageInput { id } => {
                new_message_inputs = self
                    .message_inputs
                    .iter()
                    .filter(|message_input| message_input.id != id)
                    .cloned()
                    .collect()
            }
            MessageInputsAction::DeleteSignalInput {
                message_input_id,
                id,
            } => {
                if let Some(message_input) = new_message_inputs
                    .iter_mut()
                    .find(|message_input| message_input.id == message_input_id)
                {
                    message_input.signal_inputs = message_input
                        .signal_inputs
                        .iter()
                        .filter(|signal_input| signal_input.id != id)
                        .cloned()
                        .collect();
                }
            }
        };

        Self {
            message_inputs: new_message_inputs,
        }
        .into()
    }
}

pub fn extract_input_value(event: InputEvent) -> String {
    event
        .target()
        .and_then(|target| target.dyn_into::<HtmlInputElement>().ok())
        .map(|input| input.value())
        .unwrap()
}

pub fn rebind_extracted_input_value(callback: Callback<String>) -> Callback<InputEvent> {
    Callback::from(move |event| callback.emit(extract_input_value(event)))
}

pub fn extract_select_value(event: InputEvent) -> String {
    event
        .target()
        .and_then(|target| target.dyn_into::<HtmlSelectElement>().ok())
        .map(|input| input.value())
        .unwrap()
}

pub fn rebind_extracted_select_value(callback: Callback<String>) -> Callback<InputEvent> {
    Callback::from(move |event| callback.emit(extract_select_value(event)))
}

pub struct SignalInputFactory {
    message_inputs_reducer: UseReducerHandle<MessageInputs>,
    selected_message_input_id: Uuid,
}

impl SignalInputFactory {
    pub fn new(
        message_inputs_reducer: UseReducerHandle<MessageInputs>,
        selected_message_input_id: Uuid,
    ) -> Self {
        Self { message_inputs_reducer, selected_message_input_id }
    }

    pub fn signal_input<F>(
        &self,
        closure: F,
    ) -> Callback<(SignalInput, String)>
    where
        F: Fn(&mut SignalInput, String) + 'static
    {
        let message_inputs_reducer = self.message_inputs_reducer.clone();
        let selected_message_input_id = self.selected_message_input_id.clone();

        Callback::from(move |(signal_input, value): (SignalInput, String)| {
            let mut new_signal_input = signal_input.clone();
            closure(&mut new_signal_input, value);

            message_inputs_reducer.dispatch(MessageInputsAction::UpdateSignalInput {
                message_input_id: selected_message_input_id,
                new_signal_input,
            })
        })
    }
}
