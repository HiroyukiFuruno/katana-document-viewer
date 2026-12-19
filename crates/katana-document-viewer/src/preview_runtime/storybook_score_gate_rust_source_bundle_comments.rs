pub(super) fn strip(source: &str) -> Result<String, String> {
    let mut output = String::with_capacity(source.len());
    let mut block = false;
    for line in source.lines() {
        consume_line(line, &mut block, &mut output);
        output.push('\n');
    }
    if block {
        return Err("unterminated Rust block comment".to_string());
    }
    Ok(output)
}

fn consume_line(line: &str, block: &mut bool, output: &mut String) {
    let mut text = line;
    if *block {
        let Some(end) = text.find("*/") else {
            return;
        };
        *block = false;
        text = &text[end + 2..];
    }
    while let Some(start) = text.find("/*") {
        if let Some(comment) = text.find("//").filter(|index| *index < start) {
            output.push_str(&text[..comment]);
            return;
        }
        output.push_str(&text[..start]);
        let rest = &text[start + 2..];
        let Some(end) = rest.find("*/") else {
            *block = true;
            return;
        };
        text = &rest[end + 2..];
    }
    output.push_str(text.split_once("//").map_or(text, |(code, _)| code));
}
