use wasm_bindgen::prelude::*; //it lets rust to talk to JS 

#[wasm_bindgen] // atribute macro in rust  -> makes this function available to js when we compile web assembly

pub fn greet(name: &str) -> String {
    format!("Hello How are you, {}!", name)
}
