use pulldown_cmark::{Options, Parser, html};

pub fn render_markdown(markdown: &str) -> String {
    // Lines holding only non-breaking spaces (common in pasted text) must count as blank lines.
    let markdown = markdown
        .lines()
        .map(|line| if line.trim().is_empty() { "" } else { line })
        .collect::<Vec<_>>()
        .join("\n");
    let parser = Parser::new_ext(&markdown, Options::all());
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);

    html_output.replace("<img ", "<img loading=\"lazy\" decoding=\"async\" ")
}