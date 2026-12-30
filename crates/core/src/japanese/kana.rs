//! Kana script settings and display conversion.

use jime::kana;

/// The script used for kana in Japanese preedit and candidates.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum KanaScript {
    #[default]
    Hiragana,
    Katakana,
}

impl KanaScript {
    pub const ALL: [Self; 2] = [Self::Hiragana, Self::Katakana];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Hiragana => "hiragana",
            Self::Katakana => "katakana",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|script| script.name() == name)
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Hiragana => "Hiragana",
            Self::Katakana => "Katakana",
        }
    }
}

pub(crate) fn apply_script(text: &str, script: KanaScript) -> String {
    match script {
        KanaScript::Hiragana => text.to_owned(),
        KanaScript::Katakana => kana::hiragana_to_katakana(text),
    }
}
