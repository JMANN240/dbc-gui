use std::collections::HashSet;

use can_dbc::{AttributeDefault, AttributeDefinition, AttributeValue, AttributeValueForDatabase, AttributeValueType, Comment, Dbc, Message, Symbol, Version};
use dbc_gen::{DbcSection, dbc_sections_to_string};
use dbc_gui_lib::MessageInput;
use heck::ToTitleCase;
use strum::{Display, EnumIter, EnumString, IntoEnumIterator};
use uuid::Uuid;
use yew::prelude::*;

#[derive(Debug, Clone, Copy, EnumIter, PartialEq, Eq, EnumString, Display)]
pub enum PreviewTab {
    AllMessages,
    SelectedMessage,
}

#[derive(Properties, PartialEq)]
pub struct PreviewProps {
    pub message_inputs: Vec<MessageInput>,
    pub maybe_selected_message_input_id: Option<Uuid>,
    pub maybe_selected_signal_input_id: Option<Uuid>,
}

#[function_component]
pub fn Preview(
    PreviewProps {
        message_inputs,
        maybe_selected_message_input_id,
        maybe_selected_signal_input_id,
    }: &PreviewProps,
) -> Html {
    let selected_tab = use_state(|| PreviewTab::AllMessages);

    let enabled_sections_state = use_state(|| HashSet::from([DbcSection::Messages, DbcSection::Comments]));

    let message_inputs_to_use = message_inputs
        .iter()
        .filter(|message_input| match *selected_tab {
            PreviewTab::AllMessages => true,
            PreviewTab::SelectedMessage => {
                maybe_selected_message_input_id.is_some_and(|selected_message_input_id| {
                    message_input.id == selected_message_input_id
                })
            }
        })
        .cloned()
        .collect::<Vec<_>>();

    let maybe_messages = message_inputs_to_use
        .iter()
        .cloned()
        .map(|message_input| Message::try_from(message_input))
        .collect::<Result<Vec<Message>, _>>()
        .ok();

    let maybe_dbc = maybe_messages.map(|messages| {
        let comments = messages
            .iter()
            .zip(message_inputs_to_use.into_iter())
            .flat_map(|(message, message_input)| {
                let mut comments = Vec::new();

                if !message_input.comment.is_empty() {
                    comments.push(Comment::Message {
                        id: message.id,
                        comment: message_input.comment.clone(),
                    });
                }

                for (signal, signal_input) in message
                    .signals
                    .iter()
                    .zip(message_input.signal_inputs.iter())
                {
                    if !signal_input.comment.is_empty() {
                        comments.push(Comment::Signal {
                            message_id: message.id,
                            name: signal.name.clone(),
                            comment: signal_input.comment.clone(),
                        });
                    }
                }

                comments
            })
            .collect::<Vec<Comment>>();

        Dbc {
            version: Version(String::from("")),
            new_symbols: vec![
                Symbol(String::from("NS_DESC_")),
                Symbol(String::from("CM_")),
                Symbol(String::from("BA_DEF_")),
                Symbol(String::from("BA_")),
                Symbol(String::from("VAL_")),
                Symbol(String::from("CAT_DEF_")),
                Symbol(String::from("CAT_")),
                Symbol(String::from("FILTER")),
                Symbol(String::from("BA_DEF_DEF_")),
                Symbol(String::from("EV_DATA_")),
                Symbol(String::from("ENVVAR_DATA_")),
                Symbol(String::from("SGTYPE_")),
                Symbol(String::from("SGTYPE_VAL_")),
                Symbol(String::from("BA_DEF_SGTYPE_")),
                Symbol(String::from("BA_SGTYPE_")),
                Symbol(String::from("SIG_TYPE_REF_")),
                Symbol(String::from("VAL_TABLE_")),
                Symbol(String::from("SIG_GROUP_")),
                Symbol(String::from("SIG_VALTYPE_")),
                Symbol(String::from("SIGTYPE_VALTYPE_")),
                Symbol(String::from("BO_TX_BU_")),
                Symbol(String::from("BA_DEF_REL_")),
                Symbol(String::from("BA_REL_")),
                Symbol(String::from("BA_DEF_DEF_REL_")),
                Symbol(String::from("BU_SG_REL_")),
                Symbol(String::from("BU_EV_REL_")),
                Symbol(String::from("BU_BO_REL_")),
                Symbol(String::from("SG_MUL_VAL_")),
            ],
            bit_timing: None,
            nodes: Vec::new(),
            value_tables: Vec::new(),
            messages,
            message_transmitters: Vec::new(),
            environment_variables: Vec::new(),
            environment_variable_data: Vec::new(),
            signal_types: Vec::new(),
            comments,
            attribute_definitions: vec![
                AttributeDefinition::Plain(String::from("BusType"), AttributeValueType::String),
                AttributeDefinition::Plain(String::from("DatabaseCompiler"), AttributeValueType::String),
                AttributeDefinition::Plain(String::from("DatabaseVersion"), AttributeValueType::String),
                AttributeDefinition::Plain(String::from("ProtocolType"), AttributeValueType::String),
            ],
            relation_attribute_definitions: Vec::new(),
            attribute_defaults: vec![
                AttributeDefault { name: String::from("BusType"), value: AttributeValue::String(String::from("")) },
                AttributeDefault { name: String::from("DatabaseCompiler"), value: AttributeValue::String(String::from("")) },
                AttributeDefault { name: String::from("DatabaseVersion"), value: AttributeValue::String(String::from("0.1.0")) },
                AttributeDefault { name: String::from("ProtocolType"), value: AttributeValue::String(String::from("")) },
            ],
            relation_attribute_defaults: Vec::new(),
            relation_attribute_values: Vec::new(),
            attribute_values_database: vec![
                AttributeValueForDatabase { name: String::from("BusType"), value: AttributeValue::String(String::from("CAN")) },
                AttributeValueForDatabase { name: String::from("DatabaseCompiler"), value: AttributeValue::String(String::from("Kent Software (kent.software)")) },
                AttributeValueForDatabase { name: String::from("DatabaseVersion"), value: AttributeValue::String(String::from("1.0.0")) },
                AttributeValueForDatabase { name: String::from("ProtocolType"), value: AttributeValue::String(String::from("J1939")) },
            ],
            attribute_values_node: Vec::new(),
            attribute_values_message: Vec::new(),
            attribute_values_signal: Vec::new(),
            attribute_values_env: Vec::new(),
            value_descriptions: Vec::new(),
            signal_type_refs: Vec::new(),
            signal_groups: Vec::new(),
            signal_extended_value_type_list: Vec::new(),
            extended_multiplex: Vec::new(),
        }
    });

    html! {
        <div class="border flex flex-col">
            <div class="border-black flex text-white bg-blue-500">
                {
                    PreviewTab::iter().enumerate().map(|(index, tab)| {
                        let on_click = {
                            let selected_tab = selected_tab.clone();

                            Callback::from(move |_| {
                                selected_tab.set(tab);
                            })
                        };

                        html! {
                            <PreviewTabComponent
                                tab={tab}
                                selected={tab == *selected_tab}
                                on_click={on_click}
                            />
                        }
                    }).collect::<Html>()
                }
                <div class="grow border-black border-b" />
            </div>
            <div class="p-4 grid grid-cols-[auto_minmax(0,1fr)] gap-x-4">
                {
                    DbcSection::iter().map(|section| {
                        let enabled = enabled_sections_state.contains(&section);

                        let preview_string = if enabled && let Some(dbc) = &maybe_dbc {
                            dbc_sections_to_string(dbc, &vec![section.clone()])
                        } else {
                            String::default()
                        };

                        let toggle_section = {
                            let enabled_sections_state = enabled_sections_state.clone();

                            Callback::from(move |_| {
                                let mut new_enabled_sections = (*enabled_sections_state).clone();

                                if enabled {
                                    new_enabled_sections.remove(&section);
                                } else {
                                    new_enabled_sections.insert(section);
                                }

                                enabled_sections_state.set(new_enabled_sections);
                            })
                        };

                        html! {
                            <>
                                <div>
                                    <button
                                        onclick={toggle_section}
                                        class={classes!(enabled.then_some("text-blue-500 hover:text-blue-400"), (!enabled).then_some("text-neutral-400 hover:text-neutral-500"))}
                                    >
                                        { section.to_string().to_title_case() }
                                    </button>
                                </div>
                                <pre class="font-mono pb-4 pl-4 border-l">
                                    { preview_string }
                                </pre>
                            </>
                        }
                    }).collect::<Html>()
                }
            </div>
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct PreviewTabComponentProps {
    pub tab: PreviewTab,
    pub selected: bool,
    pub on_click: Callback<MouseEvent>,
}

#[function_component]
pub fn PreviewTabComponent(
    PreviewTabComponentProps {
        tab,
        selected,
        on_click,
    }: &PreviewTabComponentProps,
) -> Html {
    let selected_tab_classes = classes!("text-black", "bg-white");
    let unselected_tab_classes = classes!(
        "border-b",
        "border-transparent",
        "border-b-black",
        "hover:bg-blue-600"
    );

    html! {
        <button
            class={
                classes!(
                    "px-2",
                    "py-1",
                    "first:border-r",
                    "not-first:border-x",
                    selected.then_some(selected_tab_classes),
                    (!selected).then_some(unselected_tab_classes)
                )
            }
            onclick={on_click}
        >
            { tab.to_string().to_title_case() }
        </button>
    }
}
