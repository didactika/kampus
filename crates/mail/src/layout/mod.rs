// ------------------------------------------------------------------------------
//
//     _  __    _    __  __ ____  _   _ ____
//    | |/ /   / \  |  \/  |  _ \| | | / ___|
//    | ' /   / _ \ | |\/| | |_) | | | \___ \
//    | . \  / ___ \| |  | |  __/| |_| |___) |
//    |_|\_\/_/   \_\_|  |_|_|    \___/|____/
//
//    Knowledge Academic Modular Platform for Universal Study
//
// ------------------------------------------------------------------------------
//
// This file is part of Kampus - https://github.com/didactika/kampus
//
// Kampus is free software: you can redistribute it and/or modify it under the terms of the
// GNU Affero General Public License as published by the Free Software Foundation, either
// version 3 of the License, or (at your option) any later version.
//
// Kampus is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without
// even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License along with Kampus.
// If not, see <https://www.gnu.org/licenses/>.
//
// @package   kampus-mail
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The page of a message: one layout for every mail, with the name, the colour and the logo of whoever sends
//! it at the top, the text in the middle, a button when the message leads somewhere, and a foot. Everything
//! written into it is escaped, and its styles are inline, as mail programs need them.

use crate::Action;

/// The colour of a brand that names none, or one that is not a colour.
pub const DEFAULT_COLOUR: &str = "#0f6f7c";

/// The name a logo sent inside the message goes by.
pub const LOGO: &str = "logo";

/// Who a message comes from, as its page tells it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Brand {
    /// Its name.
    pub name: String,
    /// Its colour, as `#rrggbb`; anything else is the default colour.
    pub colour: String,
    /// Where its logo is read from: `cid:logo` for one sent inside the message, or an address.
    pub logo: Option<String>,
    /// What the foot of every message says.
    pub foot: String,
}

/// Text with what a page would read as marks told as text.
#[must_use]
pub fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            other => escaped.push(other),
        }
    }
    escaped
}

/// A colour as a page takes it: `#rrggbb`, or the default for anything else.
fn colour(text: &str) -> &str {
    let text = text.trim();
    let hex = text.strip_prefix('#').unwrap_or("");
    if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        text
    } else {
        DEFAULT_COLOUR
    }
}

/// The colour text is read in over a colour: white over a dark one, near black over a light one.
fn over(colour: &str) -> &'static str {
    let channel = |at: usize| {
        u8::from_str_radix(colour.get(at..at + 2).unwrap_or("00"), 16).map_or(0.0, |v| f64::from(v) / 255.0)
    };
    let linear = |v: f64| {
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let luminance = 0.2126 * linear(channel(1)) + 0.7152 * linear(channel(3)) + 0.0722 * linear(channel(5));
    if luminance > 0.4 { "#101820" } else { "#ffffff" }
}

/// A line of text with its web addresses turned into links.
fn linked(line: &str) -> String {
    let mut out = String::new();
    for (index, word) in line.split(' ').enumerate() {
        if index > 0 {
            out.push(' ');
        }
        if word.starts_with("https://") || word.starts_with("http://") {
            let address = word.trim_end_matches(['.', ',', ';', ')']);
            let rest = &word[address.len()..];
            let shown = escape(address);
            out.push_str("<a href=\"");
            out.push_str(&shown);
            out.push_str("\" style=\"color:#0b5cad;word-break:break-all;\">");
            out.push_str(&shown);
            out.push_str("</a>");
            out.push_str(&escape(rest));
        } else {
            out.push_str(&escape(word));
        }
    }
    out
}

/// A text as the paragraphs of a page: one per blank line, its lines kept.
#[must_use]
pub fn paragraphs(text: &str) -> String {
    let mut out = String::new();
    for block in text.replace("\r\n", "\n").split("\n\n").map(str::trim) {
        if block.is_empty() {
            continue;
        }
        let lines: Vec<String> = block.lines().map(linked).collect();
        out.push_str("<p style=\"margin:0 0 16px;\">");
        out.push_str(&lines.join("<br>"));
        out.push_str("</p>");
    }
    out
}

/// The page of a message of a brand: its subject as the heading, its text, and its button when it has one. An address
/// of the button that ends the text goes under the button, in small letters.
#[must_use]
pub fn page(brand: &Brand, language: &str, subject: &str, text: &str, action: Option<&Action>) -> String {
    let colour = colour(&brand.colour);
    let on = over(colour);
    let name = escape(&brand.name);
    let head = brand.logo.as_deref().map_or_else(
        || name.clone(),
        |logo| {
            format!(
                "<img src=\"{}\" alt=\"{name}\" height=\"36\" style=\"display:block;height:36px;max-width:260px;border:0;\">",
                escape(logo)
            )
        },
    );
    let address = action.and_then(|action| {
        text.trim_end()
            .strip_suffix(action.url.as_str())
            .map(|rest| (rest, &action.url))
    });
    let (text, spelled) = address.map_or((text, String::new()), |(rest, url)| {
        let small = "margin:0 0 20px;font-size:13px;color:#5b6675;";
        (rest, format!("<p style=\"{small}\">{}</p>", linked(url)))
    });
    let button = action.map_or_else(String::new, |action| {
        format!(
            "<p style=\"margin:8px 0 16px;\"><a href=\"{}\" style=\"display:inline-block;background:{colour};color:{on};\
             text-decoration:none;font-weight:bold;padding:12px 22px;border-radius:999px;\">{}</a></p>{spelled}",
            escape(&action.url),
            escape(&action.label)
        )
    });
    format!(
        "<!doctype html><html lang=\"{language}\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{title}</title></head>\
         <body style=\"margin:0;padding:0;background:#f3f5f8;\">\
         <table role=\"presentation\" width=\"100%\" cellpadding=\"0\" cellspacing=\"0\" style=\"background:#f3f5f8;\">\
         <tr><td align=\"center\" style=\"padding:24px 12px;\">\
         <table role=\"presentation\" width=\"600\" cellpadding=\"0\" cellspacing=\"0\" style=\"width:100%;max-width:600px;\
         background:#ffffff;border-radius:12px;overflow:hidden;font-family:Arial,Helvetica,sans-serif;color:#1c2430;\">\
         <tr><td style=\"background:{colour};color:{on};padding:20px 28px;font-size:20px;font-weight:bold;\">{head}</td></tr>\
         <tr><td style=\"padding:28px;font-size:16px;line-height:1.5;\">\
         <h1 style=\"margin:0 0 16px;font-size:22px;line-height:1.3;color:#101820;\">{title}</h1>{body}{button}</td></tr>\
         <tr><td style=\"padding:16px 28px;border-top:1px solid #e3e8ee;font-size:13px;line-height:1.4;color:#5b6675;\">{foot}</td></tr>\
         </table></td></tr></table></body></html>",
        language = escape(language),
        title = escape(subject),
        body = paragraphs(text),
        foot = linked(&brand.foot),
    )
}
