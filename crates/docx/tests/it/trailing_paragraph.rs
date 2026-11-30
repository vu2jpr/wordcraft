//! A story that ends with a table needs a closing paragraph in OOXML. It isn't in the document,
//! so it is written with a hidden mark and takes no room; a story with no blocks keeps a plain
//! empty paragraph. Saved again, the hidden paragraph stays as it was. Synthetic documents.

use std::io::Read;
use std::sync::Arc;
use wordcraft_doc::{Block, Document, Paragraph, PartKind, Table};

fn part(bytes: &[u8], prefix: &str) -> String {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let name = (0..z.len()).filter_map(|i| z.by_index(i).ok().map(|f| f.name().to_string())).find(|n| n.starts_with(prefix)).unwrap();
    let mut s = String::new();
    z.by_name(&name).unwrap().read_to_string(&mut s).unwrap();
    s
}

/// A document whose header is `header` and whose body is one line of text.
fn with_header(header: Vec<Arc<Block>>) -> Document {
    let mut d = Document::new();
    d.body = vec![wordcraft_doc::para_block(Paragraph::with_text("Body text", Default::default()))];
    let id = d.add_part(PartKind::Header, header);
    d.last_section.headers.default = Some(id);
    d
}

#[test]
fn a_header_ending_with_a_table_gets_a_hidden_closing_paragraph() {
    let d = with_header(vec![Arc::new(Block::Table(Table::new(1, 2, 300.0)))]);
    let bytes = wordcraft_docx::write(&d).unwrap();
    let hdr = part(&bytes, "word/header");
    assert!(hdr.ends_with("</w:tbl><w:p><w:pPr><w:rPr><w:vanish/></w:rPr></w:pPr></w:p></w:hdr>"), "{hdr}");
    // Read back it is a paragraph with a hidden mark, and a second save writes it the same.
    let back = wordcraft_docx::read(&bytes).unwrap();
    let blocks = &back.parts.values().next().unwrap().blocks;
    let Some(Block::Para(p)) = blocks.last().map(|b| &**b) else { panic!("{blocks:?}") };
    assert!(p.text.is_empty() && p.mark.hidden == Some(true), "{p:?}");
    assert_eq!(part(&wordcraft_docx::write(&back).unwrap(), "word/header"), hdr);
}

#[test]
fn an_empty_story_keeps_a_plain_closing_paragraph() {
    let hdr = part(&wordcraft_docx::write(&with_header(Vec::new())).unwrap(), "word/header");
    assert!(hdr.ends_with("</w:p></w:hdr>") && !hdr.contains("w:vanish"), "{hdr}");
    // An empty table cell too: its paragraph is the cell's content, not hidden.
    let doc = part(&wordcraft_docx::write(&with_header(vec![Arc::new(Block::Table(Table::new(1, 1, 300.0)))])).unwrap(), "word/document");
    assert!(!doc.contains("w:vanish"), "{doc}");
}
