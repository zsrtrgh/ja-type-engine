use wasm_bindgen::prelude::*;
use crate::converter::kana_to_roman;

#[wasm_bindgen]
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct TypedResult {
    pub is_miss: bool,
    pub is_finish: bool,
}

#[wasm_bindgen]
#[derive(Debug)]
pub struct Word {
    example: String,
    kana: String,
    roman: Vec<Vec<String>>,
    pattern: Vec<usize>,
    char_index: usize,
    char_index2: usize,
    is_finish: bool,
}

#[wasm_bindgen]
impl Word {
    #[wasm_bindgen(constructor)]
    pub fn new(kana: &str) -> Self {
        let roman = kana_to_roman(kana);
        let pattern = vec![0; roman.len()];
        Self {
            example: kana.to_string(),
            kana: kana.to_string(),
            roman,
            pattern,
            char_index: 0,
            char_index2: 0,
            is_finish: false,
        }
    }

    pub fn typed(&mut self, key: char) -> TypedResult {
        if self.is_finish {
            return TypedResult { is_miss: false, is_finish: true };
        }

        let is_hatsuon_single_n = self.roman[self.char_index].contains(&"n".to_string()) &&
                                  self.roman[self.char_index][self.pattern[self.char_index]].starts_with('n') &&
                                  self.char_index2 == 1;

        if is_hatsuon_single_n {
            if let Some(next_kana_romans) = self.roman.get(self.char_index + 1) {
                if let Some((j, _)) = next_kana_romans.iter().enumerate().find(|(_, cand)| cand.starts_with(key)) {
                    if let Some(n_pattern_index) = self.roman[self.char_index].iter().position(|r| r == "n") {
                        self.pattern[self.char_index] = n_pattern_index;
                    } else {
                        return TypedResult { is_miss: true, is_finish: false };
                    }
                    self.pattern[self.char_index + 1] = j;
                    self.char_index += 1;
                    self.char_index2 = 1;
                    if self.char_index2 >= self.roman[self.char_index][self.pattern[self.char_index]].len() {
                        self.char_index += 1;
                        self.char_index2 = 0;
                    }
                    if self.char_index >= self.roman.len() {
                        self.is_finish = true;
                    }
                    return TypedResult { is_miss: false, is_finish: self.is_finish };
                }
            }
        }

        let current_roman_str = &self.roman[self.char_index][self.pattern[self.char_index]];
        let next_char_to_type = current_roman_str.chars().nth(self.char_index2);

        if Some(key) == next_char_to_type {
            self.char_index2 += 1;
            if self.char_index2 >= current_roman_str.len() {
                self.char_index += 1;
                self.char_index2 = 0;
                if self.char_index >= self.roman.len() {
                    self.is_finish = true;
                }
            }
            TypedResult { is_miss: false, is_finish: self.is_finish }
        } else {
            for (i, roman_candidate) in self.roman[self.char_index].iter().enumerate() {
                if roman_candidate.chars().nth(self.char_index2) == Some(key) {
                    self.pattern[self.char_index] = i;
                    return self.typed(key);
                }
            }
            TypedResult { is_miss: true, is_finish: false }
        }
    }

    #[wasm_bindgen(getter)]
    pub fn example(&self) -> String {
        self.example.clone()
    }

    #[wasm_bindgen(getter, js_name = romanAll)]
    pub fn roman_all(&self) -> String {
        self.roman
            .iter()
            .enumerate()
            .map(|(i, candidates)| candidates[self.pattern[i]].as_str())
            .collect()
    }

    #[wasm_bindgen(getter, js_name = romanTyped)]
    pub fn roman_typed(&self) -> String {
        let mut typed = String::new();
        for i in 0..self.char_index {
            typed.push_str(&self.roman[i][self.pattern[i]]);
        }
        if !self.is_finish {
            typed.push_str(&self.roman[self.char_index][self.pattern[self.char_index]][..self.char_index2]);
        }
        typed
    }

    #[wasm_bindgen(getter, js_name = romanUntyped)]
    pub fn roman_untyped(&self) -> String {
        if self.is_finish {
            return String::new();
        }
        let mut untyped = String::new();
        untyped.push_str(&self.roman[self.char_index][self.pattern[self.char_index]][self.char_index2..]);
        for i in (self.char_index + 1)..self.roman.len() {
            untyped.push_str(&self.roman[i][self.pattern[i]]);
        }
        untyped
    }
    
    #[wasm_bindgen(getter, js_name = nextKey)]
    pub fn next_key(&self) -> Option<char> {
        if self.is_finish {
            return None;
        }
        self.roman[self.char_index][self.pattern[self.char_index]].chars().nth(self.char_index2)
    }
}