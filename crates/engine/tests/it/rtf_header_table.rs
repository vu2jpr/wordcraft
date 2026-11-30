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
