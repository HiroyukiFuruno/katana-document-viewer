pub(super) fn details_body(raw: &str) -> Option<String> {
    let lower = raw.to_ascii_lowercase();
    let summary_end = lower.find("</summary>")? + "</summary>".len();
    let details_end = lower.rfind("</details>")?;
    let body = raw[summary_end..details_end]
        .replace("<div>", "")
        .replace("</div>", "")
        .replace("<p>", "")
        .replace("</p>", "")
        .replace("<br>", "\n")
        .replace("<br/>", "\n")
        .replace("<br />", "\n");
    Some(body.trim().to_string())
}
