//! Japanese romaji composition and offline kana-kanji conversion.
//!
//! The Japanese engine is kept separate from Vietnamese composition: romaji
//! rules, kana/kanji conversion, and host key handling can evolve independently.
//! The embedded converter is isolated from user history and performs no network
//! access.

use jime::romaji;

use crate::{
    action::{Modifiers, NamedKey},
    output::{KeyCode, Output},
};

mod conversion;
mod kana;

use conversion::{ConversionResult, JapaneseConverter};
pub use kana::KanaScript;

/// The `[japanese]` settings.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct JapaneseOptions {
    pub enabled: bool,
    pub script: KanaScript,
}

/// A candidate for the current Japanese conversion segment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JapaneseCandidate {
    pub surface: String,
    pub reading: String,
}

/// Stateful Japanese composition, independent of UI and platform key events.
///
/// Romaji and kana-kanji conversion are distinct steps. The converter is
/// initialized only when the user requests conversion, keeping plain typing
/// lightweight. Candidate selection and conversion data are exposed in small
/// methods for on-screen and IBus hosts.
pub struct JapaneseComposer {
    options: JapaneseOptions,
    romaji: String,
    conversion: Option<ConversionResult>,
    converter: JapaneseConverter,
}

impl std::fmt::Debug for JapaneseComposer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JapaneseComposer")
            .field("options", &self.options)
            .field("romaji", &self.romaji)
            .field("conversion", &self.conversion)
            .finish_non_exhaustive()
    }
}

impl Default for JapaneseComposer {
    fn default() -> Self {
        Self::new(JapaneseOptions::default())
    }
}

impl JapaneseComposer {
    pub fn new(options: JapaneseOptions) -> Self {
        Self {
            options,
            romaji: String::new(),
            conversion: None,
            converter: JapaneseConverter::default(),
        }
    }

    pub const fn options(&self) -> JapaneseOptions {
        self.options
    }

    /// Applying a setting change discards only the in-progress composition.
    pub fn set_options(&mut self, options: JapaneseOptions) {
        if self.options != options {
            self.options = options;
            self.reset();
        }
    }

    pub fn reset(&mut self) {
        self.romaji.clear();
        self.conversion = None;
    }

    pub fn is_composing(&self) -> bool {
        !self.romaji.is_empty()
    }

    pub fn is_converting(&self) -> bool {
        self.conversion.is_some()
    }

    pub fn raw_romaji(&self) -> &str {
        &self.romaji
    }

    /// The text currently shown as preedit.
    pub fn composing(&self) -> String {
        let text = self.conversion.as_ref().map_or_else(
            || {
                let result = romaji::compose_romaji(&self.romaji, true);
                format!("{}{}", result.converted, result.pending)
            },
            ConversionResult::surface,
        );
        match self.options.script {
            KanaScript::Hiragana => text,
            KanaScript::Katakana => kana::apply_script(&text, self.options.script),
        }
    }

    /// Adds one Latin key to the active reading.
    pub fn push_key(&mut self, key: char) -> bool {
        if !key.is_ascii_alphabetic() {
            return false;
        }
        self.conversion = None;
        self.romaji.push(key);
        true
    }

    /// Removes one key, or returns from candidate conversion to kana first.
    pub fn backspace(&mut self) -> bool {
        if self.conversion.take().is_some() {
            return true;
        }
        self.romaji.pop().is_some()
    }

    /// Runs kana-kanji conversion. If already converting, cycles the current
    /// segment's candidates.
    pub fn convert_or_next(&mut self) -> bool {
        if self.romaji.is_empty() {
            return false;
        }
        if self.conversion.is_none() {
            self.conversion = Some(self.converter.convert_romaji(&self.romaji));
            return true;
        }
        self.cycle_candidate(1)
    }

    pub fn cycle_candidate(&mut self, by: isize) -> bool {
        let Some(conversion) = &mut self.conversion else {
            return false;
        };
        let Some(segment) = conversion.segments.get_mut(conversion.active_segment) else {
            return false;
        };
        if segment.candidates.is_empty() {
            return false;
        }
        let len = segment.candidates.len() as isize;
        segment.selected = (segment.selected as isize + by).rem_euclid(len) as usize;
        true
    }

    pub fn select_candidate(&mut self, index: usize) -> bool {
        let Some(conversion) = &mut self.conversion else {
            return false;
        };
        let Some(segment) = conversion.segments.get_mut(conversion.active_segment) else {
            return false;
        };
        if index >= segment.candidates.len() {
            return false;
        }
        segment.selected = index;
        true
    }

    /// Candidate choices for the currently active conversion segment.
    pub fn candidates(&self) -> Vec<JapaneseCandidate> {
        let Some(conversion) = &self.conversion else {
            return Vec::new();
        };
        let Some(segment) = conversion.segments.get(conversion.active_segment) else {
            return Vec::new();
        };
        segment
            .candidates
            .iter()
            .map(|candidate| JapaneseCandidate {
                surface: match self.options.script {
                    KanaScript::Hiragana => candidate.surface.clone(),
                    KanaScript::Katakana => {
                        kana::apply_script(&candidate.surface, self.options.script)
                    }
                },
                reading: candidate.reading.clone(),
            })
            .collect()
    }

    pub fn selected_candidate(&self) -> Option<usize> {
        let conversion = self.conversion.as_ref()?;
        Some(conversion.segments.get(conversion.active_segment)?.selected)
    }

    /// Commits the currently shown text and clears the composition.
    pub fn take(&mut self) -> Option<String> {
        let text = self.composing();
        self.reset();
        (!text.is_empty()).then_some(text)
    }

    /// Routes an on-screen key through Japanese composition. The returned
    /// backspaces and text replace only the current preedit at the cursor.
    pub fn process_output(&mut self, output: Output) -> Vec<Output> {
        if !self.options.enabled {
            return vec![output];
        }

        match output {
            Output::Text(text) if text.chars().count() == 1 => {
                let key = text.chars().next().expect("one character");
                if key.is_ascii_alphabetic() {
                    let before = self.composing();
                    self.push_key(key);
                    return text_delta(&before, &self.composing());
                }
                if self.is_converting()
                    && let Some(index) = key
                        .to_digit(10)
                        .and_then(|digit| digit.checked_sub(1))
                        .and_then(|digit| usize::try_from(digit).ok())
                    && index < self.candidates().len()
                {
                    return self.select_candidate_output(index);
                }
                self.take();
                vec![Output::Text(text)]
            }
            Output::Key {
                key: KeyCode::Named(NamedKey::Space),
                mods: Modifiers::NONE,
            } if self.is_composing() => {
                let before = self.composing();
                if self.convert_or_next() {
                    text_delta(&before, &self.composing())
                } else {
                    vec![Output::named(NamedKey::Space, Modifiers::NONE)]
                }
            }
            Output::Key {
                key: KeyCode::Named(NamedKey::Backspace),
                mods: Modifiers::NONE,
            } if self.is_composing() => {
                let before = self.composing();
                self.backspace();
                text_delta(&before, &self.composing())
            }
            Output::Key {
                key: KeyCode::Named(NamedKey::Escape),
                mods: Modifiers::NONE,
            } if self.is_converting() => {
                let before = self.composing();
                self.backspace();
                text_delta(&before, &self.composing())
            }
            other => {
                self.take();
                vec![other]
            }
        }
    }

    /// Selects an on-screen candidate and returns the preedit replacement.
    pub fn select_candidate_output(&mut self, index: usize) -> Vec<Output> {
        let before = self.composing();
        if self.select_candidate(index) {
            text_delta(&before, &self.composing())
        } else {
            Vec::new()
        }
    }
}

fn text_delta(before: &str, after: &str) -> Vec<Output> {
    let shared = before
        .chars()
        .zip(after.chars())
        .take_while(|(left, right)| left == right)
        .count();
    let backspaces = before.chars().count() - shared;
    let mut output = vec![Output::named(NamedKey::Backspace, Modifiers::NONE); backspaces];
    let suffix: String = after.chars().skip(shared).collect();
    if !suffix.is_empty() {
        output.push(Output::Text(suffix));
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enabled() -> JapaneseComposer {
        JapaneseComposer::new(JapaneseOptions {
            enabled: true,
            ..JapaneseOptions::default()
        })
    }

    #[test]
    fn romaji_is_composed_without_loading_the_dictionary() {
        let mut composer = enabled();
        for key in "watashi".chars() {
            assert!(composer.push_key(key));
        }
        assert_eq!(composer.composing(), "わたし");
        assert!(!composer.is_converting());
        assert!(composer.candidates().is_empty());
    }

    #[test]
    fn conversion_exposes_candidates_and_selection() {
        let mut composer = enabled();
        for key in "nihon".chars() {
            composer.push_key(key);
        }
        assert!(composer.convert_or_next());
        assert!(composer.is_converting());
        assert_eq!(composer.composing(), "日本");
        let candidates = composer.candidates();
        assert!(
            candidates
                .iter()
                .any(|candidate| candidate.surface == "日本")
        );
        let current = composer.selected_candidate().unwrap();
        assert!(composer.cycle_candidate(1));
        assert_ne!(composer.selected_candidate(), Some(current));
        assert!(composer.select_candidate(current));
        assert_eq!(composer.selected_candidate(), Some(current));
    }

    #[test]
    fn conversion_handles_a_common_particle_spelling() {
        let mut composer = enabled();
        for key in "konnichiwa".chars() {
            composer.push_key(key);
        }
        assert!(composer.convert_or_next());
        assert_eq!(composer.composing(), "こんにちは");
    }

    #[test]
    fn script_setting_changes_kana_without_changing_kanji() {
        let mut composer = enabled();
        for key in "hiragana".chars() {
            composer.push_key(key);
        }
        assert_eq!(composer.composing(), "ひらがな");
        composer.set_options(JapaneseOptions {
            enabled: true,
            script: KanaScript::Katakana,
        });
        for key in "hiragana".chars() {
            composer.push_key(key);
        }
        assert_eq!(composer.composing(), "ヒラガナ");
    }

    #[test]
    fn backspace_reverts_candidate_selection_before_editing_romaji() {
        let mut composer = enabled();
        for key in "nihon".chars() {
            composer.push_key(key);
        }
        composer.convert_or_next();
        assert_eq!(composer.composing(), "日本");
        assert!(composer.backspace());
        assert_eq!(composer.composing(), "にほん");
        assert!(composer.backspace());
        assert_eq!(composer.composing(), "にほ");
    }

    #[test]
    fn selecting_the_current_candidate_does_not_type_the_selection_digit() {
        let mut composer = enabled();
        for key in "nihon".chars() {
            composer.process_output(Output::Text(key.to_string()));
        }
        composer.process_output(Output::named(NamedKey::Space, Modifiers::NONE));
        assert!(composer.is_converting());
        assert!(composer.process_output(Output::Text("1".into())).is_empty());
        assert_eq!(composer.composing(), "日本");
    }

    #[test]
    fn selecting_another_candidate_rewrites_the_composition() {
        let mut composer = enabled();
        for key in "nihon".chars() {
            composer.push_key(key);
        }
        composer.convert_or_next();
        let target = composer.candidates()[1].surface.clone();
        let output = composer.process_output(Output::Text("2".into()));
        assert_eq!(composer.composing(), target);
        assert!(!output.is_empty());
    }

    #[test]
    fn taking_a_composition_commits_and_resets_it() {
        let mut composer = enabled();
        for key in "nihon".chars() {
            composer.push_key(key);
        }
        composer.convert_or_next();
        assert_eq!(composer.take().as_deref(), Some("日本"));
        assert_eq!(composer.composing(), "");
        assert!(!composer.is_composing());
    }
}
