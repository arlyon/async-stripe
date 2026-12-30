use std::fmt::{Display, Formatter, Write};
use std::sync::LazyLock;

use indoc::writedoc;
use regex_lite::Regex;

use crate::types::RustIdent;

/// A period followed by 1 or 2 whitespaces.
static PERIOD_THEN_WHITESPACE: LazyLock<Regex> = LazyLock::new(|| regex(r"\.\s[\s]?"));

fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).expect("pattern is valid")
}

#[derive(Debug, Copy, Clone, Default)]
pub struct SerdeDeriveState {
    serialize: Option<ShouldDerive>,
    deserialize: Option<ShouldDerive>,
}

impl SerdeDeriveState {
    pub fn serialize(&mut self, kind: ShouldDerive) -> &mut Self {
        self.serialize = Some(kind);
        self
    }

    pub fn deserialize(&mut self, kind: ShouldDerive) -> &mut Self {
        self.deserialize = Some(kind);
        self
    }

    pub fn write_derives(&self, out: &mut String) {
        if let Some(derive) = self.serialize {
            write_derive(derive, SerOrDeser::Ser, out);
        }
        if let Some(derive) = self.deserialize {
            write_derive(derive, SerOrDeser::Deser, out);
        }
    }

    pub fn maybe_write_tag(&self, out: &mut String, tag: impl Display) {
        let feature_gate = match self.usage() {
            SerdeUsage::Never => {
                return;
            }
            SerdeUsage::Always => {
                let _ = writeln!(out, r#"#[serde({tag})]"#);
                return;
            }
            SerdeUsage::SerGated => SerFeatureGate::Ser,
            SerdeUsage::DeserGated => SerFeatureGate::Deser,
            SerdeUsage::EitherGated => SerFeatureGate::Either,
        };
        let _ = writeln!(out, r#"#[cfg_attr({feature_gate}, serde({tag}))]"#);
    }

    pub fn maybe_write_rename(&self, out: &mut String, rename: &str) {
        self.maybe_write_tag(out, format!(r#"rename = "{rename}""#));
    }

    fn usage(&self) -> SerdeUsage {
        match (self.serialize, self.deserialize) {
            (None, None) => SerdeUsage::Never,
            (Some(state), None) => match state {
                ShouldDerive::Always => SerdeUsage::Always,
                ShouldDerive::Gated => SerdeUsage::SerGated,
            },
            (None, Some(state)) => match state {
                ShouldDerive::Always => SerdeUsage::Always,
                ShouldDerive::Gated => SerdeUsage::DeserGated,
            },
            (Some(state_ser), Some(state_deser)) => match (state_ser, state_deser) {
                (ShouldDerive::Always, _) => SerdeUsage::Always,
                (_, ShouldDerive::Always) => SerdeUsage::Always,
                (ShouldDerive::Gated, ShouldDerive::Gated) => SerdeUsage::EitherGated,
            },
        }
    }
}

fn write_derive(derive: ShouldDerive, ser: SerOrDeser, out: &mut String) {
    match derive {
        ShouldDerive::Always => {
            let _ = writeln!(out, "#[derive(serde::{ser})]");
        }
        ShouldDerive::Gated => {
            let _ = writeln!(
                out,
                r#"#[cfg_attr(feature = "{}", derive(serde::{ser}))]"#,
                ser.feature_gate()
            );
        }
    }
}

enum SerdeUsage {
    SerGated,
    DeserGated,
    EitherGated,
    Always,
    Never,
}

#[derive(Debug, Copy, Clone)]
pub enum ShouldDerive {
    Always,
    Gated,
}

#[derive(Debug, Copy, Clone)]
enum SerFeatureGate {
    Ser,
    Deser,
    Either,
}

impl Display for SerFeatureGate {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            SerFeatureGate::Ser => r#"feature = "serialize""#,
            SerFeatureGate::Deser => r#"feature = "deserialize""#,
            SerFeatureGate::Either => r#"any(feature = "deserialize", feature = "serialize")"#,
        })
    }
}

enum SerOrDeser {
    Ser,
    Deser,
}

impl SerOrDeser {
    fn feature_gate(&self) -> &'static str {
        match self {
            Self::Ser => "serialize",
            Self::Deser => "deserialize",
        }
    }
}

pub fn write_default_impl(ident: &RustIdent, out: &mut String) {
    let _ = writedoc!(
        out,
        r"
        impl Default for {ident} {{
            fn default() -> Self {{
                Self::new()
            }}
        }}"
    );
}

impl Display for SerOrDeser {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Ser => "Serialize",
            Self::Deser => "Deserialize",
        })
    }
}

/// Write a formatted doc comment.
///
/// Where Stripe's description has reasonable line length, we follow their newline usage (happy, simple case).
/// When Stripe does not include newlines, we manually insert newlines on each sentence end.
pub fn write_doc_comment(description: &str, depth: u8) -> String {
    if description.trim().is_empty() {
        return String::new();
    }
    let mut out = String::with_capacity(description.len());
    let doc = format_doc_comment(description);

    for (i, line) in doc.split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        print_indent(&mut out, depth);
        if line.is_empty() {
            out.push_str("///");
            continue;
        }
        // If a reasonable line, follow Stripe
        if line.len() < 100 {
            out.push_str("/// ");
            out.push_str(line);
            // If an unreasonable line, inject newlines after each sentence
        } else {
            let is_list_item = line.starts_with("* ");

            for (i, part) in PERIOD_THEN_WHITESPACE.split(line).enumerate() {
                if i > 0 {
                    out.push('\n');
                }
                print_indent(&mut out, depth);

                if is_list_item && i > 0 {
                    out.push_str("///   ");
                } else {
                    out.push_str("/// ");
                }

                out.push_str(part.trim());
                if !part.is_empty() && !out.ends_with('.') {
                    out.push('.');
                }
            }
        }
    }
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

pub fn write_top_level_doc_comment(description: &str) -> String {
    let doc = format_doc_comment(description);

    let mut out = String::new();
    for (i, line) in doc.split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        if !line.is_empty() {
            out.push_str("//! ");
            out.push_str(line);
        } else {
            out.push_str("//!");
        }
    }
    out.push('\n');
    out
}

fn print_indent(out: &mut String, depth: u8) {
    for _ in 0..depth {
        out.push_str("    ");
    }
}

fn format_doc_comment(doc: &str) -> String {
    static P_TAG: LazyLock<Regex> = LazyLock::new(|| regex("<p>|</p>"));
    static BR_TAG: LazyLock<Regex> = LazyLock::new(|| regex("<br ?/?>"));
    static A_DOC_TAG: LazyLock<Regex> =
        LazyLock::new(|| regex("<a href=\"/docs/([^\"]+)\">([^<]+)</a>"));
    static A_HASH_TAG: LazyLock<Regex> =
        LazyLock::new(|| regex("<a href=\"#([^\"]+)\">([^<]+)</a>"));
    static A_HTTP_TAG: LazyLock<Regex> =
        LazyLock::new(|| regex("<a href=\"(https?://[^\"]+)\">([^<]+)</a>"));
    static CODE_TAG: LazyLock<Regex> = LazyLock::new(|| regex("<code>|</code>"));
    static EM_TAG: LazyLock<Regex> = LazyLock::new(|| regex("<em>|</em>|<i>|</i>"));
    static STRONG_TAG: LazyLock<Regex> = LazyLock::new(|| regex("<strong>|</strong>|<b>|</b>"));
    static HYPERLINK: LazyLock<Regex> = LazyLock::new(|| {
        regex(
            r"([^\(])(https?://(www\.)?[-a-zA-Z0-9@:%._\+~#=]{1,256}\.[a-zA-Z0-9()]{1,6}\b([-a-zA-Z0-9()@:%_\+.~#?&//=]*))([^\)])",
        )
    });

    let doc = P_TAG.replace_all(doc, "");
    let doc = BR_TAG.replace_all(&doc, "\n");
    let doc = A_DOC_TAG.replace_all(&doc, "[${2}](https://stripe.com/docs/${1})");
    let doc = A_HASH_TAG.replace_all(&doc, "[${2}](https://stripe.com/docs/api#${1})");
    let doc = A_HTTP_TAG.replace_all(&doc, "[$2]($1)");
    let doc = CODE_TAG.replace_all(&doc, "`");
    let doc = EM_TAG.replace_all(&doc, "_");
    let doc = STRONG_TAG.replace_all(&doc, "**");
    let doc = doc.replace("<amount>", "");
    let doc = doc.replace("</amount>", "00"); // add cents to get correct "integer" argument
    let doc = doc.replace("<currency>", "$"); // add locale formatting (we can only support one easily in our rust docs...)
    let doc = doc.replace("</currency>", "");
    let doc = HYPERLINK.replace_all(&doc, "$1<$2>$5"); // replace all hyperlinks that are not already in markdown with rust doc links
    let doc = doc.replace("[Deprecated]", r"\[Deprecated\]"); // Otherwise rustdoc creates broken intra-doc links
    doc.trim().into()
}
