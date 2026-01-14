//! Tests are organized into two groups:
//! 1. Ligatures that work (no break opportunity in the middle)
//! 2. Ligatures broken by unicode-linebreak splitting (these should pass after the fix)

use std::path::PathBuf;

use cosmic_text::{fontdb::Database, Attrs, Buffer, Family, FontSystem, Metrics, Shaping};

/// Helper to create a FontSystem with only our test fonts
fn create_test_font_system() -> FontSystem {
    let repo_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let fonts_path = PathBuf::from(&repo_dir).join("fonts");
    let mut font_db = Database::new();
    font_db.load_fonts_dir(fonts_path);
    FontSystem::new_with_locale_and_db("en-US".into(), font_db)
}

/// Get the glyph IDs produced when shaping text
fn get_glyph_ids(font_system: &mut FontSystem, text: &str, attrs: &Attrs) -> Vec<u16> {
    let metrics = Metrics::new(16.0, 20.0);
    let mut buffer = Buffer::new(font_system, metrics);
    buffer.set_size(font_system, Some(800.0), Some(100.0));
    buffer.set_text(font_system, text, attrs, Shaping::Advanced, None);
    buffer.shape_until_scroll(font_system, false);

    let mut glyph_ids = Vec::new();
    for run in buffer.layout_runs() {
        for glyph in run.glyphs.iter() {
            glyph_ids.push(glyph.glyph_id);
        }
    }
    glyph_ids
}

// =============================================================================
// WORKING LIGATURES (no unicode-linebreak split in the middle)
// These tests verify that basic ligature support works when text isn't split.
// =============================================================================

#[test]
fn test_double_equals_ligature() {
    let mut font_system = create_test_font_system();
    let attrs = Attrs::new().family(Family::Name("Fira Code"));

    let ligature_glyphs = get_glyph_ids(&mut font_system, "==", &attrs);
    let eq_glyphs = get_glyph_ids(&mut font_system, "=", &attrs);

    let combined_separate = [eq_glyphs.clone(), eq_glyphs.clone()].concat();

    assert_ne!(
        ligature_glyphs, combined_separate,
        "Ligature == should produce different glyph(s) than two separate = characters. \
         Got {:?} for '==' which equals {:?} + {:?} for '=' and '='.",
        ligature_glyphs, eq_glyphs, eq_glyphs
    );
}

#[test]
fn test_fat_arrow_ligature() {
    let mut font_system = create_test_font_system();
    let attrs = Attrs::new().family(Family::Name("Fira Code"));

    let ligature_glyphs = get_glyph_ids(&mut font_system, "=>", &attrs);
    let eq_glyphs = get_glyph_ids(&mut font_system, "=", &attrs);
    let gt_glyphs = get_glyph_ids(&mut font_system, ">", &attrs);

    let combined_separate = [eq_glyphs.clone(), gt_glyphs.clone()].concat();

    assert_ne!(
        ligature_glyphs, combined_separate,
        "Ligature => should produce different glyph(s) than separate = and > characters. \
         Got {:?} for '=>' which equals {:?} + {:?} for '=' and '>'.",
        ligature_glyphs, eq_glyphs, gt_glyphs
    );
}

#[test]
fn test_html_comment_ligature() {
    let mut font_system = create_test_font_system();
    let attrs = Attrs::new().family(Family::Name("Fira Code"));

    let glyphs_ligature = get_glyph_ids(&mut font_system, "<!--", &attrs);
    let lt_glyphs = get_glyph_ids(&mut font_system, "<", &attrs);
    let bang_glyphs = get_glyph_ids(&mut font_system, "!", &attrs);
    let dash_glyphs = get_glyph_ids(&mut font_system, "-", &attrs);

    let combined_separate = [
        lt_glyphs.clone(),
        bang_glyphs.clone(),
        dash_glyphs.clone(),
        dash_glyphs.clone(),
    ]
    .concat();

    assert_ne!(
        glyphs_ligature, combined_separate,
        "HTML comment <!-- should form ligature(s). \
         Got {:?} which equals separate characters {:?}",
        glyphs_ligature, combined_separate
    );
}

// =============================================================================
// BROKEN LIGATURES (unicode-linebreak creates a break opportunity mid-ligature)
// These tests currently FAIL and should PASS after the fix is implemented.
// =============================================================================

#[test]
fn test_pipe_arrow_ligature() {
    let mut font_system = create_test_font_system();
    let attrs = Attrs::new().family(Family::Name("Fira Code"));

    let ligature_glyphs = get_glyph_ids(&mut font_system, "|>", &attrs);
    let pipe_glyphs = get_glyph_ids(&mut font_system, "|", &attrs);
    let gt_glyphs = get_glyph_ids(&mut font_system, ">", &attrs);

    let combined_separate = [pipe_glyphs.clone(), gt_glyphs.clone()].concat();

    assert_ne!(
        ligature_glyphs, combined_separate,
        "Ligature |> should produce different glyph(s) than separate | and > characters. \
         Got {:?} for '|>' which equals {:?} + {:?} for '|' and '>'.",
        ligature_glyphs, pipe_glyphs, gt_glyphs
    );
}

#[test]
fn test_dash_arrow_ligature() {
    let mut font_system = create_test_font_system();
    let attrs = Attrs::new().family(Family::Name("Fira Code"));

    let ligature_glyphs = get_glyph_ids(&mut font_system, "->", &attrs);
    let dash_glyphs = get_glyph_ids(&mut font_system, "-", &attrs);
    let gt_glyphs = get_glyph_ids(&mut font_system, ">", &attrs);

    let combined_separate = [dash_glyphs.clone(), gt_glyphs.clone()].concat();

    assert_ne!(
        ligature_glyphs, combined_separate,
        "Ligature -> should produce different glyph(s) than separate - and > characters. \
         Got {:?} for '->' which equals {:?} + {:?} for '-' and '>'.",
        ligature_glyphs, dash_glyphs, gt_glyphs
    );
}

#[test]
fn test_not_equal_ligature() {
    let mut font_system = create_test_font_system();
    let attrs = Attrs::new().family(Family::Name("Fira Code"));

    let ligature_glyphs = get_glyph_ids(&mut font_system, "!=", &attrs);
    let bang_glyphs = get_glyph_ids(&mut font_system, "!", &attrs);
    let eq_glyphs = get_glyph_ids(&mut font_system, "=", &attrs);

    let combined_separate = [bang_glyphs.clone(), eq_glyphs.clone()].concat();

    assert_ne!(
        ligature_glyphs, combined_separate,
        "Ligature != should produce different glyph(s) than separate ! and = characters. \
         Got {:?} for '!=' which equals {:?} + {:?} for '!' and '='.",
        ligature_glyphs, bang_glyphs, eq_glyphs
    );
}

#[test]
fn test_pipe_arrow_in_code_context() {
    let mut font_system = create_test_font_system();
    let attrs = Attrs::new().family(Family::Name("Fira Code"));

    // Test |> in a realistic code context: "x |> y"
    let glyphs_in_context = get_glyph_ids(&mut font_system, "x |> y", &attrs);

    // Get the glyph IDs for the individual parts
    let x_glyphs = get_glyph_ids(&mut font_system, "x", &attrs);
    let space_glyphs = get_glyph_ids(&mut font_system, " ", &attrs);
    let pipe_glyphs = get_glyph_ids(&mut font_system, "|", &attrs);
    let gt_glyphs = get_glyph_ids(&mut font_system, ">", &attrs);
    let y_glyphs = get_glyph_ids(&mut font_system, "y", &attrs);

    // If ligature is broken, we get: x + space + | + > + space + y
    let broken_glyphs = [
        x_glyphs.clone(),
        space_glyphs.clone(),
        pipe_glyphs.clone(),
        gt_glyphs.clone(),
        space_glyphs.clone(),
        y_glyphs.clone(),
    ]
    .concat();

    assert_ne!(
        glyphs_in_context, broken_glyphs,
        "Ligature |> in context 'x |> y' should produce different glyphs than broken version. \
         Got {:?} which equals the broken sequence {:?}",
        glyphs_in_context, broken_glyphs
    );
}
