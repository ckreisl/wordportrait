//! Writes an artwork as a vector graphic.
//!
//! The outline of every word is stored once and referenced by each placement.
//! Files therefore stay small and need no installed font.

use std::io::{self, Write};

use crate::{
    config::RenderConfig,
    render::{Artwork, PlacedWord},
    text::Font,
};

/// Writes an artwork as SVG.
///
/// `config` and `font` must be the ones the artwork was rendered with.
pub fn write(
    out: &mut impl Write,
    artwork: &Artwork,
    config: &RenderConfig,
    font: &Font,
) -> io::Result<()> {
    let (width, height) = artwork.photo_size;

    writeln!(
        out,
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{width}" height="{height}" viewBox="0 0 {width} {height}">"#
    )?;
    writeln!(
        out,
        r#"<rect width="{width}" height="{height}" fill="{}"/>"#,
        hex(artwork.background)
    )?;

    writeln!(out, "<defs>")?;
    for (index, word) in config.words.iter().enumerate() {
        writeln!(out, r#"<path id="w{index}" d="{}"/>"#, font.svg_path(word))?;
    }
    writeln!(out, "</defs>")?;

    for words in artwork.words.chunk_by(|a, b| a.font_size == b.font_size) {
        write_group(out, words, words[0].font_size / font.units_per_em())?;
    }

    writeln!(out, "</svg>")
}

/// Writes words of one size. Positions are given in font units.
fn write_group(out: &mut impl Write, words: &[PlacedWord], scale: f32) -> io::Result<()> {
    writeln!(out, r#"<g transform="scale({scale})">"#)?;

    for word in words {
        writeln!(
            out,
            r##"<use xlink:href="#w{}" x="{:.0}" y="{:.0}" fill="{}"/>"##,
            word.word,
            word.x / scale,
            word.y / scale,
            hex(word.color)
        )?;
    }

    writeln!(out, "</g>")
}

fn hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}
