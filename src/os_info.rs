use std::env::var;

pub struct OsInfo {
    username: Option<String>,
}

impl OsInfo {
    fn capitalize_word(word: &str) -> String {
        let mut chars = word.chars();
        match chars.next() {
            None => String::new(),
            Some(first) => first.to_uppercase().chain(chars).collect(),
        }
    }

    fn capitalize_words(input: &str) -> String {
        input.split_whitespace().map(Self::capitalize_word).collect::<Vec<_>>().join(" ")
    }

    pub fn username(&self) -> Option<&str> {
        self.username.as_deref()
    }
}

impl Default for OsInfo {
    fn default() -> Self {
        let username = ["USER", "LOGNAME", "USERNAME"].into_iter().find_map(|key| {
            let value = var(key).ok()?;
            let capitalized = OsInfo::capitalize_words(&value);

            (!capitalized.is_empty()).then_some(capitalized)
        });

        Self { username }
    }
}