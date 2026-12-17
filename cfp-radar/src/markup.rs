//! Lightweight markup helpers used by the collector and feed readers.

pub fn strip_xml_tags(value: &str) -> String {
    let mut output = String::new();
    let mut in_tag = false;
    for ch in value.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => output.push(ch),
            _ => {}
        }
    }
    let decoded = decode_xml_text(&output);
    let mut clean = String::new();
    let mut in_tag = false;
    for ch in decoded.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => clean.push(ch),
            _ => {}
        }
    }
    clean.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn decode_xml_text(value: &str) -> String {
    value
        .replace("<![CDATA[", "")
        .replace("]]>", "")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn xml_tag(block: &str, tag: &str) -> String {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let Some(open_start) = block.find(&open) else {
        return String::new();
    };
    let Some(open_end) = block[open_start..].find('>') else {
        return String::new();
    };
    let content_start = open_start + open_end + 1;
    let Some(close_start) = block[content_start..].find(&close) else {
        return String::new();
    };
    strip_xml_tags(&block[content_start..content_start + close_start])
}

pub fn xml_blocks<'a>(xml: &'a str, tag: &str) -> Vec<&'a str> {
    let mut blocks = Vec::new();
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let mut rest = xml;
    while let Some(start) = rest.find(&open) {
        let after_start = &rest[start..];
        if !after_start
            .as_bytes()
            .get(open.len())
            .is_some_and(|byte| byte.is_ascii_whitespace() || *byte == b'>')
        {
            rest = &after_start[open.len()..];
            continue;
        }
        let Some(end) = after_start.find(&close) else {
            break;
        };
        let block_end = end + close.len();
        blocks.push(&after_start[..block_end]);
        rest = &after_start[block_end..];
    }
    blocks
}

pub fn html_link(block: &str) -> (String, String) {
    let Some(link_start) = block.find("<a") else {
        return (String::new(), String::new());
    };
    let link = &block[link_start..];
    let href = ["href=\"", "href='"]
        .iter()
        .find_map(|prefix| {
            let start = link.find(prefix)? + prefix.len();
            let quote = prefix.chars().last()?;
            Some(
                link[start..]
                    .split(quote)
                    .next()
                    .unwrap_or_default()
                    .to_string(),
            )
        })
        .unwrap_or_default();
    let title = link
        .find('>')
        .and_then(|start| link[start + 1..].find("</a>").map(|end| (start, end)))
        .map(|(start, end)| strip_xml_tags(&link[start + 1..start + 1 + end]))
        .unwrap_or_default();
    (decode_xml_text(&href), title)
}
