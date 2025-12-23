use std::error::Error;

use can_dbc::{ByteOrder, Message, MessageId, MultiplexIndicator, Signal, Transmitter, ValueType};
use multiparse::Multiparse;
use serde::{Deserialize, Serialize};
use strum::{EnumIter, EnumString};
use uuid::Uuid;

#[derive(Debug, PartialEq, Eq, Copy, Clone, EnumIter, EnumString)]
pub enum MessageIdType {
    Standard,
    Extended,
}

#[derive(Debug, PartialEq, Eq, Copy, Clone, EnumIter, EnumString)]
pub enum SignalValueType {
    Signed,
    Unsigned,
}

#[derive(Debug, PartialEq, Eq, Copy, Clone, EnumIter, EnumString)]
pub enum SignalByteOrder {
    LittleEndian,
    BigEndian,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct MessageInput {
    pub id: Uuid,
    pub name: String,
    pub can_id: String,
    pub type_: MessageIdType,
    pub size: String,
    pub comment: String,
    pub signal_inputs: Vec<SignalInput>,
}

impl MessageInput {
    pub fn default_with_signal_inputs(signal_inputs: Vec<SignalInput>) -> Self {
        Self {
            signal_inputs,
            ..Default::default()
        }
    }
}

impl Default for MessageInput {
    fn default() -> Self {
        MessageInput {
            id: Uuid::new_v4(),
            name: String::default(),
            can_id: String::from("0"),
            type_: MessageIdType::Extended,
            size: String::from("0"),
            comment: String::default(),
            signal_inputs: Vec::default(),
        }
    }
}

impl TryFrom<MessageInput> for Message {
    type Error = Box<dyn Error>;

    fn try_from(message_input: MessageInput) -> Result<Self, Self::Error> {
        Ok(Self {
            id: match message_input.type_ {
                MessageIdType::Standard => MessageId::Standard(message_input.can_id.multiparse()?),
                MessageIdType::Extended => MessageId::Extended(message_input.can_id.multiparse()?),
            },
            name: message_input.name,
            size: message_input.size.parse()?,
            transmitter: Transmitter::VectorXXX,
            signals: message_input
                .signal_inputs
                .into_iter()
                .map(Signal::try_from)
                .collect::<Result<Vec<_>, _>>()?,
        })
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct SignalInput {
    pub id: Uuid,
    pub name: String,
    pub start_bit: String,
    pub size: String,
    pub byte_order: SignalByteOrder,
    pub value_type: SignalValueType,
    pub factor: String,
    pub offset: String,
    pub min: String,
    pub max: String,
    pub unit: String,
    pub comment: String,
}

impl Default for SignalInput {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4(),
            name: String::default(),
            start_bit: String::from("0"),
            size: String::from("1"),
            byte_order: SignalByteOrder::LittleEndian,
            value_type: SignalValueType::Unsigned,
            factor: String::from("1"),
            offset: String::from("0"),
            min: String::from("0"),
            max: String::from("0"),
            unit: String::default(),
            comment: String::default(),
        }
    }
}

impl TryFrom<SignalInput> for Signal {
    type Error = Box<dyn Error>;

    fn try_from(signal_input: SignalInput) -> Result<Self, Self::Error> {
        Ok(Signal {
            name: signal_input.name,
            multiplexer_indicator: MultiplexIndicator::Plain,
            start_bit: signal_input.start_bit.parse()?,
            size: signal_input.size.parse()?,
            byte_order: match signal_input.byte_order {
                SignalByteOrder::BigEndian => ByteOrder::BigEndian,
                SignalByteOrder::LittleEndian => ByteOrder::LittleEndian,
            },
            value_type: match signal_input.value_type {
                SignalValueType::Signed => ValueType::Signed,
                SignalValueType::Unsigned => ValueType::Unsigned,
            },
            factor: signal_input.factor.parse()?,
            offset: signal_input.offset.parse()?,
            min: signal_input.min.parse()?,
            max: signal_input.max.parse()?,
            unit: signal_input.unit,
            receivers: vec![String::from("Vector__XXX")],
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReadUser {
    pub id: i64,
    pub username: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RegisterRequest {
    pub username: String,
    pub password: String,
    pub confirm_password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenClaims {
    pub sub: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenResponse {
    pub token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PostMessageRequest {
    pub name: String,
    pub can_id: i64,
    pub size: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReadMessage {
    pub uuid: Uuid,
    pub user_id: i64,
    pub name: String,
    pub can_id: i64,
    pub size: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReadSignal {
    pub uuid: Uuid,
    pub message_uuid: Uuid,
    pub name: String,
    pub value_type: ValueType,
    pub byte_order: ByteOrder,
    pub start_bit: u64,
    pub length: u64,
    pub factor: f64,
    pub offset: f64,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub unit: Option<String>,
    pub comment: String,
}
