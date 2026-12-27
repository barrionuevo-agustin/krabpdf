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
}

impl PageFooter {
    pub(super) fn stylesheet(&self) -> Result<String, RenderError> {
        let format = self.page_number_format.as_deref().unwrap_or_default();
        if self.text.len() > 2048 || format.len() > 128 {
            return Err(RenderError::InvalidInput("page footer text is too long"));
        }

        let mut css = String::from("@page {\n");
        if !self.text.is_empty() {
            css.push_str("@bottom-left { content: ");
            css_string(&self.text, &mut css);
            css.push_str("; font-size: 8px; color: #56616b; text-align: left; }\n");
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
            css.push_str(
                "; font-size: 8px; color: #56616b; text-align: right; white-space: nowrap; }\n",
            );
        }
        css.push('}');
        Ok(css)
    }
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
        };
        let stylesheet = footer.stylesheet().unwrap();
        assert!(stylesheet.contains(r#""Ref. \"A\" \26  \3c control\3e  {page}""#));
        assert!(stylesheet.contains(r#""Página " counter(page) " de " counter(pages)"#));
    }
}
