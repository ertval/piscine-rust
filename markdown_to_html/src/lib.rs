pub fn markdown_to_html(s: &str) -> String {
    let mut result = String::new();
    let mut strong_open = false;
    let mut em_open = false;

    let mut last_line_block = false;

    for chunk in s.split_inclusive('\n') {
        let (line, newline) = if chunk.ends_with('\n') {
            (&chunk[..chunk.len() - 1], "\n")
        } else {
            (chunk, "")
        };

        let (leading, rest) = split_leading_spaces(line);

        let mut is_block = false;
        let converted = if let Some(content) = rest.strip_prefix("### ") {
            is_block = true;
            let inner = render_inline(content, &mut strong_open, &mut em_open);
            format!("{}<h3>{}</h3>", leading, inner)
        } else if let Some(content) = rest.strip_prefix("## ") {
            is_block = true;
            let inner = render_inline(content, &mut strong_open, &mut em_open);
            format!("{}<h2>{}</h2>", leading, inner)
        } else if let Some(content) = rest.strip_prefix("# ") {
            is_block = true;
            let inner = render_inline(content, &mut strong_open, &mut em_open);
            format!("{}<h1>{}</h1>", leading, inner)
        } else if let Some(content) = rest.strip_prefix("> ") {
            is_block = true;
            let inner = render_inline(content, &mut strong_open, &mut em_open);
            format!("{}<blockquote>{}</blockquote>", leading, inner)
        } else {
            render_inline(line, &mut strong_open, &mut em_open)
        };

        result.push_str(&converted);
        result.push_str(newline);
        last_line_block = is_block;
    }

    if s.ends_with('\n') {
        if !result.ends_with('\n') {
            result.push('\n');
        }
    } else if last_line_block {
        result.push('\n');
    }

    result
}

fn split_leading_spaces(line: &str) -> (&str, &str) {
    let mut idx = 0;
    for (pos, ch) in line.char_indices() {
        if ch == ' ' {
            idx = pos + 1;
        } else {
            break;
        }
    }
    (&line[..idx], &line[idx..])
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
