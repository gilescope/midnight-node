
use minicbor::{
    data::Tag,
    decode::{Decoder, ExtendedToken, ExtendedTokenizer, Token},
};
use serde_json::{Number, Value};

use crate::js_error::JsError;

/// Position info in the CBOR input (offset + length).
#[derive(Clone, Debug)]
pub struct CborPos {
    pub offset: usize,
    pub length: usize,
}

/// Collection types, including indefinite string/bytes *as arrays of chunks*.
#[derive(Clone, Debug)]
pub enum CborCollection {
    Tag(Option<Value>, Tag, CborPos, CborPos),
    Array(Value, Option<usize>, usize, CborPos, CborPos),
    Map(Value, Option<Value>, Option<usize>, usize, CborPos, CborPos),

    /// Stores a list of chunk tokens for an indefinite string.
    IndefiniteString(Vec<Value>, CborPos, CborPos),
    /// Stores a list of chunk tokens for an indefinite byte string.
    IndefiniteBytes(Vec<Value>, CborPos, CborPos),
}

impl CborCollection {
    /// Create a new root array collection with zero offset/length.
    pub fn new_array() -> Self { unreachable!() 













}

    /// Create a new collection from the given token (array, map, tag, or indefinite string/bytes).
    pub fn new_collection(token: &ExtendedToken) -> Result<Self, JsError> { unreachable!() 




















































}

    /// Add a `new_value` to this collection. If `finalizer` is `true`, it indicates a CBOR `break`.
    pub fn add_value(
        &mut self,
        new_value: Value,
        value_pos: &CborPos,
        finalizer: bool,
    ) -> Result<(), JsError> { unreachable!() 























































































}

    /// Returns true if this collection is complete on its own (without a break).
    /// - Arrays/Maps are complete if they have definite length and we've reached it.
    /// - Tags are complete once they have a value.
    /// - Indefinite strings/bytes never "auto-complete" (need a break).
    pub fn is_collection_finished(&self) -> bool { unreachable!() 












}

    /// Finalize this collection and convert it to a full JSON Value (with metadata).
    pub fn to_value(self) -> Result<Value, JsError> { unreachable!() 



























































































}

    /// Convert to a *simple* value, discarding metadata.
    /// For indefinite string/bytes, we just store an array of chunk tokens as JSON.
    pub fn to_simple_value(self) -> Value { unreachable!() 







}

    /// Get the overall position info for this collection
    pub fn get_full_pos(&self) -> CborPos { unreachable!() 







}
}

/// Extend the position if `value_pos` goes beyond current `struct_pos`.
pub fn extend_pos(struct_pos: &CborPos, value_pos: &CborPos) -> CborPos { unreachable!() 










}

/// Build a map entry object: `{ "key": <...>, "value": <...> }`.
pub fn build_map_value(key: Value, value: Value) -> Value { unreachable!() 




}

/// Convert a `CborPos` into JSON.
pub fn cbor_pos_to_value(pos: &CborPos) -> Value { unreachable!() 




}

/// Creates an `ExtendedTokenizer` from raw CBOR data.
pub fn get_tokenizer<'a>(data: &'a[u8]) -> ExtendedTokenizer<'a> { unreachable!() 

}

/// Parse a stream of tokens into a serde_json::Value that includes structure metadata.
pub fn get_value(tokenizer: ExtendedTokenizer) -> Result<Value, JsError> { unreachable!() 



























































}

/// Try to collapse the stack of collections if the top is "finished".
pub fn collapse_collections(
    mut stack: Vec<CborCollection>,
) -> Result<Vec<CborCollection>, JsError> { unreachable!() 















}

/// Check if `token` starts a new collection (map, array, tag, or indefinite string/bytes).
pub fn is_token_collection(token: &Token) -> bool { unreachable!() 










}

/// Check if `token` is the break marker for an indefinite-length collection.
pub fn is_break_token(token: &Token) -> bool { unreachable!() 

}

/// Convert an `ExtendedToken` to JSON: { "position_info", "type", "value" }
pub fn extended_token_to_value(token: &ExtendedToken, pos: &CborPos) -> Result<Value, JsError> { unreachable!() 






}

/// Convert a single Token to a JSON value. Collection starters return error.
pub fn token_to_value(token: &Token) -> Result<Value, JsError> { unreachable!() 

































}

/// Convert float to JSON number if possible.
fn num_to_f64(f: f64) -> Result<Value, JsError> { unreachable!() 



}

/// Return a human-readable name for each Token variant.
pub fn get_token_name(token: &Token) -> String { unreachable!() 





























}

/// Human-readable tag name
pub fn get_tag_name(tag: &Tag) -> String { unreachable!() 


















}
