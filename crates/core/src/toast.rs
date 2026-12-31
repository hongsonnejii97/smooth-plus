//! What a notification says and shows, taken from its original text (XML).

/// The words in it, one entry for each piece of text that is not empty.
pub fn lines(xml: &str) -> Vec<String> {
    let mut out = vec![];
    // Buttons and fields come after the visible part.
    let mut rest = &xml[..xml.find("</visual").unwrap_or(xml.len())];
    while let Some(i) = rest.find("<text") {
        rest = &rest[i + 5..];
        let Some(end) = end_of_tag(rest) else { break };
        let (tag, after) = (&rest[..end], &rest[end + 1..]);
        rest = after;
        if tag.ends_with('/') || !tag.is_empty() && !tag.starts_with(char::is_whitespace) {
            continue;
        }
        let Some(n) = after.find("</text") else { break };
        let words = match after[..n].trim().strip_prefix("<![CDATA[").and_then(|t| t.strip_suffix("]]>")) {
            Some(t) => t.trim().to_string(),
            None => plain(&after[..n]).trim().to_string(),
        };
        rest = &after[n..];
        if !words.is_empty() {
            // However a file ends its lines, XML has only one way.
            out.push(words.replace("\r\n", "\n"));
        }
    }
    out
}
/// A `>` inside of quotes does not end a tag.
fn end_of_tag(s: &str) -> Option<usize> {
    let mut quote = None;
    s.char_indices().find_map(|(i, c)| {
        match (quote, c) {
            (None, '>') => return Some(i),
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), _) if q == c => quote = None,
            _ => {}
        }
        None
    })
}

/// A picture shown beside the words, usually whoever wrote them.
#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    pub path: String,
    pub round: bool,
}

/// An app's taskbar badge value from Windows' notification store.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadgeValue {
    Count(u32),
    Alert,
}

/// Reads `<badge value="5"/>` or an alert glyph such as `<badge value="newMessage"/>`.
pub fn badge_value(xml: &str) -> Option<BadgeValue> {
    let rest = &xml[xml.find("<badge")? + 6..];
    let tag = &rest[..end_of_tag(rest)?];
    if !tag.starts_with(char::is_whitespace) {
        return None;
    }
    let value = attr(tag, "value")?;
    let value = value.trim();
    if let Ok(n) = value.parse::<u32>() {
        return (n > 0).then_some(BadgeValue::Count(n));
    }
    match value.to_ascii_lowercase().as_str() {
        "alert" | "attention" | "newmessage" | "activity" | "alarm" => Some(BadgeValue::Alert),
        _ => None,
    }
}

/// The picture that stands in for the app's icon, if it is a file on this PC.
pub fn face(xml: &str) -> Option<Face> {
    let mut rest = xml;
    while let Some(i) = rest.find("<image") {
        rest = &rest[i + 6..];
        let tag = &rest[..rest.find('>')?];
        if attr(tag, "placement").is_some_and(|p| p.eq_ignore_ascii_case("appLogoOverride")) {
            let path = file(&attr(tag, "src")?)?;
            return Some(Face { path, round: attr(tag, "hint-crop").is_some_and(|c| c.eq_ignore_ascii_case("circle")) });
        }
    }
    None
}

/// Where a click on it leads, if that is an address anybody can open. Everything else in `launch` is
/// for the program that sent it.
pub fn link(xml: &str) -> Option<String> {
    let rest = &xml[xml.find("<toast")? + 6..];
    let tag = &rest[..end_of_tag(rest)?];
    if !tag.starts_with(char::is_whitespace) || !attr(tag, "activationType")?.eq_ignore_ascii_case("protocol") {
        return None;
    }
    attr(tag, "launch").filter(|l| is_link(l))
}
/// Opaque arguments belong to the app's registered toast callback, never a shell command.
pub fn foreground_arguments(xml: &str) -> Option<String> {
    let rest = &xml[xml.find("<toast")? + 6..];
    let tag = &rest[..end_of_tag(rest)?];
    if !tag.starts_with(char::is_whitespace) || attr(tag, "activationType").is_some_and(|t| !t.eq_ignore_ascii_case("foreground")) {
        return None;
    }
    attr(tag, "launch").filter(|l| !l.is_empty())
}
/// Electron programs (Discord, Slack, Zalo and others) rarely write click arguments into their toasts.
/// They remember which notification leads where under the toast's Tag, and expect it back as `type=click&tag=...`.
pub fn electron_arguments(xml: &str, tag: &str) -> Option<String> {
    let rest = &xml[xml.find("<toast")? + 6..];
    if !rest.starts_with([' ', '\t', '\r', '\n', '>', '/']) {
        return None;
    }
    let first = &rest[..end_of_tag(rest)?];
    if attr(first, "activationType").is_some() || attr(first, "launch").is_some_and(|l| !l.is_empty()) {
        return None;
    }
    (!tag.is_empty() && !tag.contains(['&', '='])).then(|| format!("type=click&tag={tag}"))
}
/// Arguments for a toast's registered callback, including Electron's Tag-based activation.
pub fn activation_arguments(xml: &str, tag: &str) -> Option<String> {
    foreground_arguments(xml).or_else(|| electron_arguments(xml, tag))
}
/// `ms-settings:…` or `https://…`, but no file and nothing that starts a program by its path.
fn is_link(s: &str) -> bool {
    let Some((scheme, _)) = s.split_once(':') else { return false };
    // One letter is a drive.
    let named = scheme.len() > 1 && scheme.starts_with(|c: char| c.is_ascii_alphabetic()) && scheme.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    named && !["file", "shell"].iter().any(|n| scheme.eq_ignore_ascii_case(n))
}

fn attr(tag: &str, name: &str) -> Option<String> {
    let mut at = 0;
    loop {
        let i = at + tag[at..].find(name)?;
        at = i + name.len();
        let Some(v) = tag[at..].trim_start().strip_prefix('=').map(str::trim_start) else { continue };
        if !tag[..i].ends_with(char::is_whitespace) {
            continue;
        }
        let q = v.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        let v = &v[1..];
        return Some(plain(&v[..v.find(q)?]));
    }
}
fn plain(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let end = rest.find(';').unwrap_or(0);
        let c = match rest.get(1..end).unwrap_or("") {
            "quot" => Some('"'),
            "apos" => Some('\''),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "amp" => Some('&'),
            n => n.strip_prefix('#').and_then(|n| n.strip_prefix(['x', 'X']).map_or_else(|| n.parse().ok(), |h| u32::from_str_radix(h, 16).ok())).and_then(char::from_u32),
        };
        // Whatever it is instead stays as it is.
        out.push(c.unwrap_or('&'));
        rest = &rest[if c.is_some() { end + 1 } else { 1 }..];
    }
    out + rest
}
/// `C:\…` or `file:///C:/…`. Whatever would have to be fetched is left alone.
fn file(src: &str) -> Option<String> {
    let p = match src.get(..5) {
        Some(f) if f.eq_ignore_ascii_case("file:") => decode(src[5..].trim_start_matches('/')),
        _ => src.to_string(),
    };
    let p = p.replace('/', "\\");
    let b = p.as_bytes();
    (b.len() > 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\').then_some(p)
}
fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = vec![];
    let mut i = 0;
    while i < b.len() {
        match (b[i], s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())) {
            (b'%', Some(c)) => {
                out.push(c);
                i += 3;
            }
            (c, _) => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn foreground_arguments_go_only_to_the_registered_callback() {
        assert_eq!(foreground_arguments(r#"<toast launch="chat=42&amp;message=7"><visual/></toast>"#), Some("chat=42&message=7".into()));
        assert_eq!(foreground_arguments(r#"<toast activationType="foreground" launch="opaque &quot;arg&quot;"/>"#), Some("opaque \"arg\"".into()));
        assert_eq!(foreground_arguments(r#"<toast activationType="protocol" launch="zalo:chat/42"/>"#), None);
        assert_eq!(foreground_arguments(r#"<toast activationType="background" launch="reply"/>"#), None);
        assert_eq!(foreground_arguments(r#"<toast><visual/></toast>"#), None);
        assert_eq!(foreground_arguments(r#"<toaster launch="bad"/>"#), None);
    }
    #[test]
    fn electron_toasts_use_their_tag_as_click_arguments() {
        let xml = r#"<toast><visual><binding template="ToastGeneric"><text>Tin nhắn mới</text></binding></visual></toast>"#;
        assert_eq!(electron_arguments(xml, "n#https://zalo.me#07"), Some("type=click&tag=n#https://zalo.me#07".into()));
        assert_eq!(electron_arguments(xml, ""), None);
        assert_eq!(electron_arguments(xml, "a&b"), None);
        assert_eq!(electron_arguments(xml, "a=b"), None);
        assert_eq!(electron_arguments(r#"<toast launch="chat=7"/>"#, "tag"), None);
        assert_eq!(electron_arguments(r#"<toast activationType="protocol" launch="https://a.b"/>"#, "tag"), None);
        assert_eq!(electron_arguments(r#"<toast launch=""/>"#, "tag").as_deref(), Some("type=click&tag=tag"));
        assert_eq!(activation_arguments(r#"<toast launch="chat=7"/>"#, "tag").as_deref(), Some("chat=7"));
        assert_eq!(activation_arguments(xml, "tag").as_deref(), Some("type=click&tag=tag"));
    }
    #[test]
    fn reads_the_words() {
        let xml = &r#"<toast launch="a>b"><visual><binding template="ToastGeneric"><text hint-maxLines="1"> Ola &amp; Jan </text><text/><text></text>
            <image src="x"/><group><subgroup><text id='2' lang="a>b">1 &lt; 2 &#380;&#x142;&nbsp;</text></subgroup></group><text><![CDATA[a & b]]></text><text>c{end}d</text></binding></visual>
            <actions><input id="r" type="text"/><action content="x"/><text>no</text></actions></toast>"#
            .replace("{end}", "\r\n");
        assert_eq!(lines(xml), ["Ola & Jan", "1 < 2 żł&nbsp;", "a & b", "c\nd"]);
        for x in ["", "<text", "<text>", "<text>ą", "<texts>a</texts>", "<text a=\"", "<toast><visual/></toast>", "&", "<text>&</text"] {
            assert!(lines(x).iter().all(|l| l == "&"), "{x}");
        }
    }
    #[test]
    fn finds_who_wrote() {
        let f = |p: &str, round| Some(Face { path: p.into(), round });
        assert_eq!(face(r#"<toast><image placement="hero" src="C:\a.png"/><image placement="appLogoOverride" hint-crop="circle" src="C:\b &amp; c.png"/></toast>"#), f(r"C:\b & c.png", true));
        assert_eq!(face("<image src='file:///C%3A%5CTemp%5Cz%C4%85b.png' placement = 'appLogoOverride'/>"), f(r"C:\Temp\ząb.png", false));
        assert_eq!(face(r#"<image id="1" placement="appLogoOverride" src="C:\Temp/x"/>"#), f(r"C:\Temp\x", false));
    }
    #[test]
    fn finds_where_a_click_leads() {
        let to = |l: &str| Some(l.to_string());
        assert_eq!(link(r#"<toast activationType="protocol" launch="ms-settings:printers"><visual/></toast>"#), to("ms-settings:printers"));
        assert_eq!(link("<?xml version='1.0'?><toast launch='https://example.com/?a=1&amp;b=>' scenario='reminder' activationType = 'Protocol'/>"), to("https://example.com/?a=1&b=>"));
        for x in [
            "",
            "<toast",
            "<toast>",
            "<toasts activationType=\"protocol\" launch=\"a-b:c\"/>",
            // Only the program itself knows what this means.
            r#"<toast launch="ms-settings:printers"/>"#,
            r#"<toast activationType="foreground" launch="ms-settings:printers"/>"#,
            r#"<toast activationType="protocol"/>"#,
            // A button leads somewhere else than the notification.
            r#"<toast><actions><action activationType="protocol" launch="ms-settings:printers"/></actions></toast>"#,
            // Nothing that would start a program or open a file.
            r#"<toast activationType="protocol" launch=""/>"#,
            r#"<toast activationType="protocol" launch="calc.exe"/>"#,
            r#"<toast activationType="protocol" launch="C:\Windows\notepad.exe"/>"#,
            r#"<toast activationType="protocol" launch="\\server\a.exe"/>"#,
            r#"<toast activationType="protocol" launch="File:///C:/Windows/notepad.exe"/>"#,
            r#"<toast activationType="protocol" launch="shell:AppsFolder\x"/>"#,
            r#"<toast activationType="protocol" launch=" ms-settings:printers"/>"#,
            r#"<toast activationType="protocol" launch="1a:b"/>"#,
        ] {
            assert_eq!(link(x), None, "{x}");
        }
    }
    #[test]
    fn leaves_the_rest_alone() {
        for x in [
            "",
            "<image",
            "<image >",
            r#"<image src="C:\a.png"/>"#,
            r#"<image placement="appLogoOverride" src="https://example.com/a.png"/>"#,
            r#"<image placement="appLogoOverride" src="ms-appx:///a.png"/>"#,
            r#"<image placement="appLogoOverride" src="\\server\a.png"/>"#,
            r#"<image placement="appLogoOverride" xsrc="C:\a.png"/>"#,
            "<image placement=\"appLogoOverride\" src=\"ą",
        ] {
            assert_eq!(face(x), None, "{x}");
        }
    }
    #[test]
    fn reads_badge_values() {
        assert_eq!(badge_value(r#"<badge value="7"/>"#), Some(BadgeValue::Count(7)));
        assert_eq!(badge_value(r#"<?xml version="1.0"?><badge version="1" value='125'/>"#), Some(BadgeValue::Count(125)));
        assert_eq!(badge_value(r#"<badge value="newMessage"/>"#), Some(BadgeValue::Alert));
        assert_eq!(badge_value(r#"<badge value="alert"/>"#), Some(BadgeValue::Alert));
        assert_eq!(badge_value(r#"<badge value="attention"/>"#), Some(BadgeValue::Alert));
        for x in ["", "<badge/>", r#"<badge value="0"/>"#, r#"<badge value="none"/>"#, r#"<badge value="available"/>"#, r#"<badge value="playing"/>"#, r#"<badges value="3"/>"#] {
            assert_eq!(badge_value(x), None, "{x}");
        }
    }
}
