/// Hand-drawn 5x7 bitmap font, one entry per glyph.
pub const GLYPHS: &[(&str, [&str; 7])] = &[
    (
        "A",
        [".XXX.", "X...X", "X...X", "XXXXX", "X...X", "X...X", "X...X"],
    ),
    (
        "B",
        ["XXXX.", "X...X", "X...X", "XXXX.", "X...X", "X...X", "XXXX."],
    ),
    (
        "C",
        [".XXXX", "X....", "X....", "X....", "X....", "X....", ".XXXX"],
    ),
    (
        "D",
        ["XXXX.", "X...X", "X...X", "X...X", "X...X", "X...X", "XXXX."],
    ),
    (
        "E",
        ["XXXXX", "X....", "X....", "XXXX.", "X....", "X....", "XXXXX"],
    ),
    ("F", ["XXXXX", "X....", "X....", "XXXX.", "X....", "X....", "X...."]),
    (
        "G",
        [".XXXX", "X....", "X....", "X..XX", "X...X", "X...X", ".XXXX"],
    ),
    (
        "H",
        ["X...X", "X...X", "X...X", "XXXXX", "X...X", "X...X", "X...X"],
    ),
    (
        "I",
        ["XXXXX", "..X..", "..X..", "..X..", "..X..", "..X..", "XXXXX"],
    ),
    (
        "J",
        ["....X", "....X", "....X", "....X", "X...X", "X...X", ".XXX."],
    ),
    (
        "K",
        ["X...X", "X..X.", "X.X..", "XX...", "X.X..", "X..X.", "X...X"],
    ),
    ("L", ["X....", "X....", "X....", "X....", "X....", "X....", "XXXXX"]),
    (
        "M",
        ["X...X", "XX.XX", "X.X.X", "X.X.X", "X...X", "X...X", "X...X"],
    ),
    (
        "N",
        ["X...X", "XX..X", "X.X.X", "X..XX", "X...X", "X...X", "X...X"],
    ),
    (
        "O",
        [".XXX.", "X...X", "X...X", "X...X", "X...X", "X...X", ".XXX."],
    ),
    (
        "P",
        ["XXXX.", "X...X", "X...X", "XXXX.", "X....", "X....", "X...."],
    ),
    (
        "Q",
        [".XXX.", "X...X", "X...X", "X...X", "X.X.X", "X..X.", ".XX.X"],
    ),
    (
        "R",
        ["XXXX.", "X...X", "X...X", "XXXX.", "X.X..", "X..X.", "X...X"],
    ),
    (
        "S",
        [".XXXX", "X....", "X....", ".XXX.", "....X", "....X", "XXXX."],
    ),
    (
        "T",
        ["XXXXX", "..X..", "..X..", "..X..", "..X..", "..X..", "..X.."],
    ),
    ("U", ["X...X", "X...X", "X...X", "X...X", "X...X", "X...X", ".XXX."]),
    (
        "V",
        ["X...X", "X...X", "X...X", "X...X", ".X.X.", ".X.X.", "..X.."],
    ),
    (
        "W",
        ["X...X", "X...X", "X...X", "X.X.X", "X.X.X", "XX.XX", "X...X"],
    ),
    (
        "X",
        ["X...X", "X...X", ".X.X.", "..X..", ".X.X.", "X...X", "X...X"],
    ),
    (
        "Y",
        ["X...X", "X...X", ".X.X.", "..X..", "..X..", "..X..", "..X.."],
    ),
    (
        "Z",
        ["XXXXX", "....X", "...X.", "..X..", ".X...", "X....", "XXXXX"],
    ),
    (
        "0",
        [".XXX.", "X...X", "X..XX", "X.X.X", "XX..X", "X...X", ".XXX."],
    ),
    (
        "1",
        ["..X..", ".XX..", "..X..", "..X..", "..X..", "..X..", ".XXX."],
    ),
    (
        "2",
        [".XXX.", "X...X", "....X", "...X.", "..X..", ".X...", "XXXXX"],
    ),
    (
        "3",
        ["XXXX.", "....X", "....X", ".XXX.", "....X", "....X", "XXXX."],
    ),
    (
        "4",
        ["...X.", "..XX.", "..X.X", ".X..X", "XXXXX", "...X.", "...X."],
    ),
    (
        "5",
        ["XXXXX", "X....", "X....", "XXXX.", "....X", "....X", "XXXX."],
    ),
    (
        "6",
        [".XXX.", "X....", "X....", "XXXX.", "X...X", "X...X", ".XXX."],
    ),
    (
        "7",
        ["XXXXX", "....X", "...X.", "..X..", ".X...", ".X...", ".X..."],
    ),
    (
        "8",
        [".XXX.", "X...X", "X...X", ".XXX.", "X...X", "X...X", ".XXX."],
    ),
    (
        "9",
        [".XXX.", "X...X", "X...X", ".XXXX", "....X", "....X", ".XXX."],
    ),
    (" ", [".....", ".....", ".....", ".....", ".....", ".....", "....."]),
    (
        "$",
        ["..X..", ".XXXX", "X.X..", ".XXX.", "..X.X", "XXXX.", "..X.."],
    ),
    (
        ":",
        [".....", "..X..", "..X..", ".....", "..X..", "..X..", "....."],
    ),
    (
        "!",
        ["..X..", "..X..", "..X..", "..X..", "..X..", ".....", "..X.."],
    ),
    (
        ".",
        [".....", ".....", ".....", ".....", ".....", "..X..", "....."],
    ),
    (
        "-",
        [".....", ".....", ".....", "XXXXX", ".....", ".....", "....."],
    ),
    (
        "/",
        ["....X", "....X", "...X.", "..X..", ".X...", "X....", "X...."],
    ),
    (
        "%",
        ["XX..X", "XX..X", "...X.", "..X..", ".X...", "X..XX", "X..XX"],
    ),
    (
        "+",
        [".....", "..X..", "..X..", "XXXXX", "..X..", "..X..", "....."],
    ),
    (
        "*",
        [".....", "X.X.X", ".XXX.", "XXXXX", ".XXX.", "X.X.X", "....."],
    ),
    (
        ",",
        [".....", ".....", ".....", ".....", "..X..", "..X..", ".X..."],
    ),
    (
        "'",
        ["..X..", "..X..", ".....", ".....", ".....", ".....", "....."],
    ),
    (
        "?",
        [".XXX.", "X...X", "....X", "...X.", "..X..", ".....", "..X.."],
    ),
];

pub fn glyph(ch: char) -> Option<&'static [&'static str; 7]> {
    let up = ch.to_ascii_uppercase();
    GLYPHS
        .iter()
        .find(|(name, _)| name.chars().next() == Some(up))
        .map(|(_, rows)| rows)
}

pub fn has_glyph(ch: char) -> bool {
    glyph(ch).is_some()
}

/// Width of a string in pixels for the given glyph pixel scale (5 px glyphs + 1 px spacing).
pub fn text_width(s: &str, scale: f32) -> f32 {
    if s.is_empty() {
        return 0.0;
    }
    s.chars().count() as f32 * 6.0 * scale - scale
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_rows_have_5_columns() {
        for (name, rows) in GLYPHS {
            assert_eq!(rows.len(), 7, "glyph {}", name);
            for r in rows {
                assert_eq!(r.len(), 5, "glyph {}", name);
                assert!(
                    r.chars().all(|c| c == 'X' || c == '.'),
                    "glyph {}",
                    name
                );
            }
        }
    }

    #[test]
    fn hud_strings_supported() {
        for c in "GTA RUST WGPU CITY $001250 WASTED BUSTED 12:34 PAUSED KM/H WASD MOUSE ENTER CAR MISSION PASSED! +$150 DOWNTOWN DELIVERY COMPLETE".chars() {
            assert!(has_glyph(c), "missing glyph for {:?}", c);
        }
    }

    #[test]
    fn width_matches() {
        assert!((text_width("AAA", 2.0) - 34.0).abs() < 1e-5);
    }
}
