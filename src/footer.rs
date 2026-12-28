use std::fmt::Write;

use serde::{Deserialize, Serialize};

use crate::RenderError;

/// A repeated footer laid out in the bottom page margin.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PageFooter {
    /// Literal text at the left of the footer.
    pub text: String,
    /// Right-aligned text with optional `{page}` and `{pages}` placeholders.
    pub page_number_format: Option<String>,
    /// Distance from the top of the bottom margin to the footer content.
    pub top_inset_mm: Option<f32>,
    /// Distance inward from the left edge of the footer area.
    pub left_inset_mm: Option<f32>,
    /// Distance inward from the right edge of the footer area.
    pub right_inset_mm: Option<f32>,
}

impl PageFooter {
    pub(super) fn stylesheet(&self) -> Result<String, RenderError> {
        let format = self.page_number_format.as_deref().unwrap_or_default();
        if self.text.len() > 2048 || format.len() > 128 {
            return Err(RenderError::InvalidInput("page footer text is too long"));
        }
        let top = validate_inset(self.top_inset_mm)?
            .map_or_else(String::new, |value| format!(" padding-top: {value}mm;"));
        let left = validate_inset(self.left_inset_mm)?.map_or_else(String::new, |value| {
            format!(" transform: translateX({value}mm);")
        });
        let right = validate_inset(self.right_inset_mm)?.map_or_else(String::new, |value| {
            format!(" transform: translateX({}mm);", -value)
        });

        let mut css = String::from("@page {\n");
        if !self.text.is_empty() {
            css.push_str("@bottom-left { content: ");
            css_string(&self.text, &mut css);
            writeln!(
                css,
                "; font-size: 8px; color: #56616b; text-align: left;{top}{left} }}"
            )
            .unwrap();
        }
        if !format.is_empty() {
            css.push_str("@bottom-right { content:");
            let mut remaining = format;
            while let Some((index, counter, token)) = [("page", "{page}"), ("pages", "{pages}")]
                .into_iter()
                .filter_map(|(counter, token)| {
                    remaining.find(token).map(|index| (index, counter, token))
                })
                .min_by_key(|(index, _, _)| *index)
            {
                if index > 0 {
                    css.push(' ');
                    css_string(&remaining[..index], &mut css);
                }
                write!(css, " counter({counter})").unwrap();
                remaining = &remaining[index + token.len()..];
            }
            if !remaining.is_empty() {
                css.push(' ');
                css_string(remaining, &mut css);
            }
            writeln!(
                css,
                "; font-size: 8px; color: #56616b; text-align: right; white-space: nowrap;{top}{right} }}"
            )
            .unwrap();
        }
        css.push('}');
        Ok(css)
    }
}

fn validate_inset(value: Option<f32>) -> Result<Option<f32>, RenderError> {
    if value.is_some_and(|value| !(0.0..=2000.0).contains(&value)) {
        return Err(RenderError::InvalidInput(
            "page footer inset is out of range",
        ));
    }
    Ok(value)
}

fn css_string(text: &str, css: &mut String) {
    css.push('"');
    for character in text.chars() {
        match character {
            '"' | '\\' => {
                css.push('\\');
                css.push(character);
            }
            '<' | '>' | '&' => write!(css, "\\{:x} ", character as u32).unwrap(),
            character if character.is_control() => css.push(' '),
            character => css.push(character),
        }
    }
    css.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn footer_encodes_literal_text_and_only_expands_number_placeholders_on_the_right() {
        let footer = PageFooter {
            text: "Ref. \"A\" & <control> {page}".into(),
            page_number_format: Some("Página {page} de {pages}".into()),
            top_inset_mm: Some(9.9),
            left_inset_mm: Some(0.1),
            right_inset_mm: Some(0.2),
        };
        let stylesheet = footer.stylesheet().unwrap();
        assert!(stylesheet.contains(r#""Ref. \"A\" \26  \3c control\3e  {page}""#));
        assert!(stylesheet.contains(r#""Página " counter(page) " de " counter(pages)"#));
        assert_eq!(stylesheet.matches("padding-top: 9.9mm").count(), 2);
        assert!(
            stylesheet
                .contains("text-align: left; padding-top: 9.9mm; transform: translateX(0.1mm);")
        );
        assert!(
            stylesheet.contains(
                "white-space: nowrap; padding-top: 9.9mm; transform: translateX(-0.2mm);"
            )
        );
    }
}
