//! Adapter around the offline kana-kanji backend.

pub(crate) use jime::converter::ConversionResult;
use jime::converter::Converter;

#[derive(Default)]
pub(crate) struct JapaneseConverter(Option<Converter>);

impl JapaneseConverter {
    pub(crate) fn convert_romaji(&mut self, reading: &str) -> ConversionResult {
        self.0
            .get_or_insert_with(Converter::isolated)
            .convert_romaji(reading)
    }
}
