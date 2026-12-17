pub fn escape_html(html: &str) -> String {
    html.replace("&", "&amp;")
        .replace(" ", "&nbsp;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
        .replace("\"", "&quot;")
        .replace("'", "&#39;")
}

pub fn replace_double_quotes(s: &str) -> String {
    s.replace("'", "&#39;").replace('"', "'")
}
