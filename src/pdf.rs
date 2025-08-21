use anyhow::{Context, Ok};

const NAROU_HEADING_FONT: &str = "F6";

pub(crate) struct Heading {
    pub(crate) page_id: (u32, u16),
    pub(crate) title: String,
}

impl Heading {
    pub(crate) fn new(page_id: (u32, u16), title: String) -> Self {
        Self { page_id, title }
    }
}

pub(crate) async fn load_pdf(filename: &str) -> anyhow::Result<lopdf::Document> {
    lopdf::Document::load(filename)
        .await
        .context("ファイルの読み込みに失敗しました")
}

pub(crate) fn extract_headings(document: &lopdf::Document) -> anyhow::Result<Vec<Heading>> {
    let mut headings: Vec<Heading> = vec![];
    let pages = document.get_pages();

    for (_, page_id) in pages {
        let data = document.get_page_content(page_id)?;
        let content = lopdf::content::Content::decode(&data)?;

        let mut prev_font: Option<String> = None;
        let mut current_font: Option<String> = None;
        let mut buffer = String::new();

        for op in content.operations.iter() {
            match op.operator.as_str() {
                "Tf" => {
                    if let Some(object) = op.operands.first() {
                        let font = String::from_utf8_lossy(
                            document.dereference(object).unwrap().1.as_name().unwrap(),
                        )
                        .to_string();
                        prev_font = current_font.clone();
                        current_font = Some(font);
                    }

                    if !buffer.is_empty()
                        && prev_font == Some(NAROU_HEADING_FONT.to_string())
                        && current_font != Some(NAROU_HEADING_FONT.to_string())
                    {
                        headings.push(Heading::new(page_id, buffer.to_owned()));
                        buffer.clear();
                    }
                }
                "Tj" | "TJ" => {
                    if let Some(object) = op.operands.first()
                        && current_font == Some(NAROU_HEADING_FONT.to_string())
                    {
                        let bytes = document.dereference(object)?.1.as_str()?;
                        let decoded = decode_utf16be(bytes);
                        buffer.push_str(&decoded);
                    }
                }
                _ => {}
            }
        }
    }
    Ok(headings)
}

pub(crate) fn create_outline(
    document: &mut lopdf::Document,
    headings: &[Heading],
) -> anyhow::Result<()> {
    let outline_id = document.new_object_id();
    let outline_dict = create_outline_dict(headings.len() as u32);
    document
        .objects
        .insert(outline_id, lopdf::Object::Dictionary(outline_dict));

    let mut prev_id: Option<lopdf::ObjectId> = None;
    let mut first_id: Option<lopdf::ObjectId> = None;
    let mut last_id: Option<lopdf::ObjectId> = None;

    headings.iter().for_each(|heading| {
        let bookmark_id = document.new_object_id();
        let dest = vec![
            lopdf::Object::Reference(heading.page_id),
            lopdf::Object::Name("Fit".into()),
        ];

        let mut dict = lopdf::Dictionary::new();
        dict.set(
            "Title",
            lopdf::Object::string_literal(lopdf::encode_utf16_be(&heading.title)),
        );
        dict.set("Parent", outline_id);
        dict.set("Dest", lopdf::Object::Array(dest));

        if let Some(prev) = prev_id {
            dict.set("Prev", prev);
            if let Some(lopdf::Object::Dictionary(prev_dict)) = document.objects.get_mut(&prev) {
                prev_dict.set("Next", bookmark_id);
            }
        }

        if first_id.is_none() {
            first_id = Some(bookmark_id);
        }
        last_id = Some(bookmark_id);

        document
            .objects
            .insert(bookmark_id, lopdf::Object::Dictionary(dict));
        prev_id = Some(bookmark_id);
    });

    if let Some(lopdf::Object::Dictionary(root)) = document.objects.get_mut(&outline_id) {
        if let Some(fid) = first_id {
            root.set("First", fid);
        }
        if let Some(lid) = last_id {
            root.set("Last", lid);
        }
    }

    let catalog_id = document.trailer.get(b"Root")?.as_reference()?;
    if let Some(lopdf::Object::Dictionary(catalog)) = document.objects.get_mut(&catalog_id) {
        catalog.set("Outlines", outline_id);
    }
    Ok(())
}

pub(crate) fn save_pdf(document: &mut lopdf::Document, filename: &str) -> anyhow::Result<()> {
    document.save(filename)?;
    Ok(())
}

fn decode_utf16be(bytes: &[u8]) -> String {
    let mut out = String::new();
    for chunk in bytes.chunks(2) {
        if chunk.len() == 2 {
            let code = u16::from_be_bytes([chunk[0], chunk[1]]);
            if let Some(ch) = char::from_u32(code as u32) {
                out.push(ch);
            }
        }
    }
    out
}

fn create_outline_dict(count: u32) -> lopdf::Dictionary {
    let mut dict = lopdf::Dictionary::new();
    dict.set("Type", "Outlines");
    dict.set("Count", count);

    dict
}
