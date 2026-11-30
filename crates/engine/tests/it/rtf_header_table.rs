//! An RTF whose header ends with a table, written out as `.docx`, lays out as the RTF does.
//! OOXML ends every story with a paragraph, so the writer adds one after the header's table;
//! as a visible paragraph it made the header a line taller and moved every page's text down
//! (CDISC-style TLF tables gained pages). The RTF is original and synthetic, with invented text.

use std::io::Read;

use wordcraft_layout::{DocLayout, LayoutCache, LayoutOptions, Placed, layout};

const RTF: &str = r"{\rtf1\ansi\ansicpg1252\deff0{\fonttbl{\f0 Courier New;}}
\paperw15840\paperh12240\margl1440\margr1440\margt1440\margb1440\landscape
{\header\pard\plain\qr{\fs20 Page {\field{\*\fldinst PAGE}{\fldrslt 1}} of {\field{\*\fldinst NUMPAGES}{\fldrslt 1}}}\par
\pard\plain\qc{\fs20 Table 9.1 Invented summary of made-up values}\par
\trowd\trgaph0\cellx4000\cellx8000\cellx12960
\pard\intbl\ql{\fs20 {}}\cell
\pard\intbl\qc{\fs20 Group A}\cell
\pard\intbl\qc{\fs20 Group B}\cell
\row
}
\trowd\trgaph0\cellx4000\cellx8000\cellx12960
\pard\intbl\ql{\fs20 Measure one}\cell
\pard\intbl\qc{\fs20 12 (40%)}\cell
\pard\intbl\qc{\fs20 15 (50%)}\cell
\row
\trowd\trgaph0\cellx4000\cellx8000\cellx12960
\pard\intbl\ql{\fs20 {}}\cell
\pard\intbl\qc{\fs20 {}}\cell
\pard\intbl\qc{\fs20 {}}\cell
\row
\trowd\trgaph0\cellx4000\cellx8000\cellx12960
\pard\intbl\ql{\fs20 Measure two}\cell
\pard\intbl\qc{\fs20 3 (10%)}\cell
\pard\intbl\qc{\fs20 7 (23%)}\cell
\row
\pard\plain{\fs20 Source: invented for this test.}\par
}";

/// The top of every body line on every page.
fn body_tops(l: &DocLayout) -> Vec<(usize, i32)> {
    l.pages
        .iter()
        .enumerate()
        .flat_map(|(n, p)| {
            p.items.iter().filter_map(move |it| match it {
                Placed::Lines { story: wordcraft_doc::StoryRef::Body, y, .. } => Some((n, (y * 100.0).round() as i32)),
                _ => None,
            })
        })
        .collect()
}

fn header_xml(docx: &[u8]) -> String {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(docx)).unwrap();
    let name = (0..zip.len()).filter_map(|i| zip.by_index(i).ok().map(|f| f.name().to_string())).find(|n| n.starts_with("word/header")).unwrap();
    let mut xml = String::new();
    zip.by_name(&name).unwrap().read_to_string(&mut xml).unwrap();
    xml
}

#[test]
fn an_rtf_header_ending_in_a_table_lays_out_the_same_from_docx() {
    let rtf = wordcraft_formats::import("rtf", RTF.as_bytes()).unwrap().unwrap();
    let docx = wordcraft_docx::write(&rtf).unwrap();
    let back = wordcraft_docx::read(&docx).unwrap();
    let opts = LayoutOptions::default();
    let (direct, round) = (layout(&rtf, &mut LayoutCache::new(), &opts), layout(&back, &mut LayoutCache::new(), &opts));
    assert_eq!(direct.pages.len(), round.pages.len());
    let (a, b) = (body_tops(&direct), body_tops(&round));
    assert!(!a.is_empty());
    assert_eq!(a, b, "every body line, empty table rows included, starts where the RTF puts it");
}

#[test]
fn the_header_written_from_rtf_survives_a_second_save() {
    let rtf = wordcraft_formats::import("rtf", RTF.as_bytes()).unwrap().unwrap();
    let first = wordcraft_docx::write(&rtf).unwrap();
    let second = wordcraft_docx::write(&wordcraft_docx::read(&first).unwrap()).unwrap();
    assert_eq!(header_xml(&first), header_xml(&second));
}

/// An empty table cell is as tall as the size in effect at its mark, as Word lays it out
/// (storytold/craft-libs#4386): SAS sets `\fs20` at the top level, so a row of empty cells is a
/// 10 pt line, as tall as a row of 10 pt text, not a 12 pt one.
#[test]
fn a_row_of_empty_fs20_cells_is_as_tall_as_a_row_of_text() {
    let row = |cell: &str| format!("\\trowd\\cellx4000\\cellx8000\n{cell}\n{cell}\n\\row\n");
    let rtf = format!(
        "{{\\rtf1\\ansi\\deff0{{\\fonttbl{{\\f0 Courier New;}}}}\n\\fs20\n{}{}{}{}\\pard\\fs20 End\\par}}",
        row(r"\pard\intbl{\fs20 Made-up}\cell"),
        row(r"\pard\intbl{\fs20 {}}\cell"),
        row(r"\pard\intbl{\fs20 Made-up}\cell"),
        row(r"\pard\intbl{\fs20 {}}\cell"),
    );
    let doc = wordcraft_formats::import("rtf", rtf.as_bytes()).unwrap().unwrap();
    let l = layout(&doc, &mut LayoutCache::new(), &LayoutOptions::default());
    // The first cell's line top in each row, then the paragraph after the table.
    let tops: Vec<f32> = l.pages[0]
        .items
        .iter()
        .filter_map(|it| match it {
            Placed::Lines { story: wordcraft_doc::StoryRef::Body, path, y, .. } if path.0.get(2).is_none_or(|c| *c == 0) => Some(*y),
            _ => None,
        })
        .collect();
    let steps: Vec<f32> = tops.windows(2).map(|w| w[1] - w[0]).collect();
    assert_eq!(steps.len(), 4, "{tops:?}");
    assert!((steps[1] - steps[0]).abs() < 0.01, "the empty row is as tall as the text row: {steps:?}");
    assert!((steps[3] - steps[2]).abs() < 0.01, "{steps:?}");
}
