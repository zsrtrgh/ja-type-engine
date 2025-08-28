use crate::data::ROMAN_MAP;

fn is_small_char(c: char) -> bool {
    matches!(c, 'ゃ' | 'ゅ' | 'ょ' | 'ぁ' | 'ぃ' | 'ぅ' | 'ぇ' | 'ぉ')
}

fn to_half_width(c: char) -> char {
    const FULL_WIDTH_UPPER_A: u32 = 'Ａ' as u32;
    const HALF_WIDTH_UPPER_A: u32 = 'A' as u32;
    const FULL_WIDTH_LOWER_A: u32 = 'ａ' as u32;
    const HALF_WIDTH_LOWER_A: u32 = 'a' as u32;

    let val = c as u32;
    if val >= FULL_WIDTH_UPPER_A && val <= 'Ｚ' as u32 {
        return std::char::from_u32(val - FULL_WIDTH_UPPER_A + HALF_WIDTH_UPPER_A).unwrap_or(c);
    }
    if val >= FULL_WIDTH_LOWER_A && val <= 'ｚ' as u32 {
        return std::char::from_u32(val - FULL_WIDTH_LOWER_A + HALF_WIDTH_LOWER_A).unwrap_or(c);
    }
    c
}

pub fn kana_to_roman(kana: &str) -> Vec<Vec<String>> {
    let mut result = Vec::new();
    let mut chars = kana.chars().peekable();

    while let Some(current_char) = chars.next() {
        if current_char.is_ascii_alphabetic() || ('Ａ'..='Ｚ').contains(&current_char) || ('ａ'..='ｚ').contains(&current_char) {
            result.push(vec![to_half_width(current_char).to_string()]);
            continue;
        }

        if current_char == '&' {
            let mut special_str = String::from("&");
            for _ in 0..7 {
                if let Some(c) = chars.next() {
                    special_str.push(c);
                } else {
                    break;
                }
            }
            result.push(vec![special_str]);
            continue;
        }
        
        if current_char == 'っ' {
            let mut combined = false;
            if let Some(&next_char) = chars.peek() {
                let next_kana_str = next_char.to_string();
                if let Some(next_romans_slice) = ROMAN_MAP.get(next_kana_str.as_str()) {
                    if let Some(first_roman) = next_romans_slice.get(0) {
                        if !first_roman.starts_with(|c| "aiueon,.".contains(c)) {
                            combined = true;
                        }
                    }
                }
            }

            if combined {
                let mut next_kana = chars.next().unwrap().to_string();
                
                if let Some(&small_char) = chars.peek() {
                    if is_small_char(small_char) {
                        let temp_combined = format!("{}{}", next_kana.chars().next().unwrap(), small_char);
                        if ROMAN_MAP.contains_key(temp_combined.as_str()) {
                            next_kana = temp_combined;
                            chars.next();
                        }
                    }
                }

                let next_romans = *ROMAN_MAP.get(next_kana.as_str()).unwrap();
                let mut current_roman = Vec::new();

                let doubled_consonants: Vec<String> = next_romans
                    .iter()
                    .filter(|r| !r.starts_with('i') && !r.starts_with('u'))
                    .filter_map(|r| r.chars().next().map(|c| format!("{}{}", c, r)))
                    .collect();
                current_roman.extend(doubled_consonants);

                let default_sokuon = *ROMAN_MAP.get("っ").unwrap();
                for prefix in default_sokuon {
                    for suffix in next_romans {
                        current_roman.push(format!("{}{}", prefix, suffix));
                    }
                }
                
                result.push(current_roman);

            } else {
                result.push(ROMAN_MAP.get("っ").unwrap().iter().map(|s| s.to_string()).collect());
            }
            continue;
        }

        let mut current_kana = current_char.to_string();

        if let Some(&next_char) = chars.peek() {
            if is_small_char(next_char) {
                let combined = format!("{}{}", current_char, next_char);
                if ROMAN_MAP.contains_key(combined.as_str()) {
                    current_kana = combined;
                    chars.next();
                }
            }
        }

        if current_kana == "ん" {
            let mut n_romans: Vec<&str> = ROMAN_MAP.get("ん").unwrap().to_vec();
            let mut should_pop = false;

            if let Some(&next_char) = chars.peek() {
                let next_kana_str = next_char.to_string();
                if let Some(next_romans) = ROMAN_MAP.get(&next_kana_str.as_str()) {
                    if let Some(first_roman) = next_romans.get(0) {
                       if let Some(first_char) = first_roman.chars().next() {
                           if "aiueony".contains(first_char) {
                               should_pop = true;
                           }
                       }
                    }
                } else {
                    if !('Ａ'..='Ｚ').contains(&next_char) && !('ａ'..='ｚ').contains(&next_char) {
                        should_pop = true;
                    }
                }
            } else {
                should_pop = true;
            }

            if should_pop {
                 n_romans.retain(|&r| r != "n");
            }
            result.push(n_romans.iter().map(|s| s.to_string()).collect());
            continue;
        }

        if let Some(romans) = ROMAN_MAP.get(current_kana.as_str()) {
            result.push(romans.iter().map(|s| s.to_string()).collect());
        } else {
            result.push(vec![current_kana]);
        }
    }

    result
}