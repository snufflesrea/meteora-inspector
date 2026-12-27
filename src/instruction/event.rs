use anyhow::{Result, anyhow};
use borsh::BorshDeserialize;

#[derive(Debug)]
pub struct DecodedEvent {
    pub name: String,
    pub data: SwapEventData,
}

#[derive(Debug)]
pub enum SwapEventData {
    Swap(SwapEvent),
    Swap2Evt(Swap2Evt),
    Swap3Evt(Swap3Evt),
}

#[derive(Debug, BorshDeserialize)]
pub struct SwapEvent {
    pub lb_pair: [u8; 32],
    pub from: [u8; 32],
    pub start_bin_id: i32,
    pub end_bin_id: i32,
    pub amount_in: u64,
    pub amount_out: u64,
    pub swap_for_y: bool,
    pub fee: u64,
    pub protocol_fee: u64,
    pub fee_bps: u128,
    pub host_fee: u64,
}

#[derive(Debug, BorshDeserialize)]
pub struct Swap2Evt {
    pub lb_pair: [u8; 32],
    pub from: [u8; 32],
    pub start_bin_id: i32,
    pub end_bin_id: i32,
    pub swap_for_y: bool,
    pub fee_bps: u128,
    pub amount_in: u64,
    pub amount_left: u64,
    pub amount_out: u64,
    pub mm_fee: u64,
    pub protocol_fee: u64,
    pub limit_order_fee: u64,
    pub host_fee: u64,
    pub fees_on_input: bool,
    pub fees_on_token_x: bool,
}

#[derive(Debug, BorshDeserialize)]
pub struct Swap3Evt {
    pub lb_pair: [u8; 32],
    pub from: [u8; 32],
    pub start_bin_id: i32,
    pub end_bin_id: i32,
    pub swap_for_y: bool,
    pub fee_bps: u128,
    pub included_transfer_fee_amount_in: u64,
    pub excluded_transfer_fee_amount_in: u64,
    pub included_transfer_fee_amount_out: u64,
    pub excluded_transfer_fee_amount_out: u64,
    pub amount_left: u64,
    pub mm_fee: u64,
    pub protocol_fee: u64,
    pub limit_order_fee: u64,
    pub host_fee: u64,
    pub fees_on_input: bool,
    pub fees_on_token_x: bool,
}

pub fn decode_swap_event(name: &str, payload: &[u8]) -> Result<Option<DecodedEvent>> {
    let data = match name {
        "Swap" => SwapEventData::Swap(SwapEvent::try_from_slice(payload)?),

        "Swap2Evt" => SwapEventData::Swap2Evt(Swap2Evt::try_from_slice(payload)?),

        "Swap3Evt" => SwapEventData::Swap3Evt(Swap3Evt::try_from_slice(payload)?),

        // Other Meteora events are not decoded yet.
        _ => return Ok(None),
    };

    Ok(Some(DecodedEvent {
        name: name.to_string(),
        data,
    }))
}
