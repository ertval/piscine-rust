pub fn markdown_to_html(s: &str) -> String {
    let mut result = String::new();
    let mut strong_open = false;
    let mut em_open = false;

    for chunk in s.split_inclusive('\n') {
        let (line, newline) = if chunk.ends_with('\n') {
            (&chunk[..chunk.len() - 1], "\n")
        } else {
            (chunk, "")
        };

        let converted = if let Some(content) = line.strip_prefix("### ") {
            let inner = render_inline(content, &mut strong_open, &mut em_open);
            format!("<h3>{}</h3>", inner)
        } else if let Some(content) = line.strip_prefix("## ") {
            let inner = render_inline(content, &mut strong_open, &mut em_open);
            format!("<h2>{}</h2>", inner)
        } else if let Some(content) = line.strip_prefix("# ") {
            let inner = render_inline(content, &mut strong_open, &mut em_open);
            format!("<h1>{}</h1>", inner)
        } else if let Some(content) = line.strip_prefix("> ") {
            let inner = render_inline(content, &mut strong_open, &mut em_open);
            format!("<blockquote>{}</blockquote>", inner)
        } else {
            render_inline(line, &mut strong_open, &mut em_open)
        };

        result.push_str(&converted);
        result.push_str(newline);
    }

    result
}

fn render_inline(s: &str, strong_open: &mut bool, em_open: &mut bool) -> String {
    let mut out = String::new();
    let mut chars = s.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '*' {
            if matches!(chars.peek(), Some('*')) {
                chars.next();
                if *strong_open {
                    out.push_str("</strong>");
                } else {
                    out.push_str("<strong>");
                }
                *strong_open = !*strong_open;
            } else {
                if *em_open {
                    out.push_str("</em>");
                } else {
                    out.push_str("<em>");
                }
                *em_open = !*em_open;
            }
        } else {
            out.push(ch);
        }
    }

    out
}
