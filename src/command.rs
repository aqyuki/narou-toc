use crate::pdf::{create_outline, extract_headings, load_pdf, save_pdf};

#[derive(clap::Parser, Debug, Clone)]
pub(crate) struct Args {
    /// 対象のファイル名
    pub(crate) filename: String,

    /// 出力対象のファイル
    pub(crate) output: Option<String>,
}

pub(crate) async fn create_toc(args: Args) -> anyhow::Result<()> {
    let mut document = load_pdf(&args.filename).await?;
    let headings = extract_headings(&document)?;
    create_outline(&mut document, &headings)?;

    match args.output {
        Some(output) => save_pdf(&mut document, &output)?,
        None => save_pdf(&mut document, &args.filename)?,
    };

    Ok(())
}
