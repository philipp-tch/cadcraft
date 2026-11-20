use super::args::ConvertArgs;
use super::error::Result;
use super::output::{Streams, export_framed, export_window, read_note_messages, skipped_message, undrawn_message};
use super::{open, unicode};
use crate::error::CliError;
use cadcraft_engine::Session;
use serde_json::json;

pub(crate) fn convert(a: &ConvertArgs, io: &mut Streams) -> Result {
    let i = unicode(&a.input)?;
    let framing = a.framing.framing();
    let mut s = Session::empty();
    open(&mut s, &a.input)?;
    let d = s.doc()?;
    for m in read_note_messages(d, i).into_iter().chain(skipped_message(d, i)) {
        io.errln(format_args!("{m}"));
    }
    if cadcraft_io::is_image(&a.output)
        && let Some(m) = undrawn_message(s.doc()?, i)
    {
        io.errln(format_args!("{m}"));
    }
    if !a.layouts.is_empty() {
        return convert_layouts(&mut s, &a.layouts, unicode(&a.output)?, io);
    }
    let window = export_window(&s, framing, None)?;
    export_framed(&s, &a.output, window, io)
}

/// Plot layouts at their page setup. One layout writes `OUT.pdf`; several (or `all`) write
/// `OUT-<layout>.pdf` each, as `publish` does.
///
/// Added in the Otto fork of CADCraft (github.com/philipp-tch/cadcraft): `convert --layout`
/// from PR #1268, carried onto the 0.20 command line.
fn convert_layouts(s: &mut Session, layouts: &[String], out: &str, io: &mut Streams) -> Result {
    if !out.to_ascii_lowercase().ends_with(".pdf") {
        return Err(CliError::Layout(format!("--layout only applies to PDF output, not `{out}`")));
    }
    if let [one] = layouts
        && !one.eq_ignore_ascii_case("all")
    {
        let r = s.execute("exportpdf", &json!({ "path": out, "layout": one }))?;
        io.errln(format_args!("wrote {out} ({} bytes, layout {one})", r["bytes"].as_u64().unwrap_or(0)));
        return Ok(());
    }
    if layouts.len() > 1 && layouts.iter().any(|l| l.eq_ignore_ascii_case("all")) {
        return Err(CliError::Layout("--layout all cannot be combined with layout names".into()));
    }
    let mut q = json!({ "path": out });
    if !layouts.iter().any(|l| l.eq_ignore_ascii_case("all")) {
        q["layouts"] = json!(layouts);
    }
    let r = s.execute("publish", &q)?;
    for sheet in r["sheets"].as_array().into_iter().flatten() {
        io.errln(format_args!(
            "wrote {} ({} bytes, layout {})",
            sheet["path"].as_str().unwrap_or("?"),
            sheet["bytes"].as_u64().unwrap_or(0),
            sheet["layout"].as_str().unwrap_or("?")
        ));
    }
    Ok(())
}
