//! The Help menu: the manual and the C64's hardware reference as pages in the browser, made from their
//! Markdown, which the installer brings along; the SDK's reference from rustdoc, which the tool host builds.
//! As in Visual Studio, help opens in the browser.

use std::path::{Path, PathBuf};

use pulldown_cmark::{CowStr, Event, Options, Parser, Tag, TagEnd, html};

/// What the Help menu shows from its own files. Each is `README.md` in its folder, and `README.de.md` in German.
pub const BOOKS: [(&str, cc_lang::Text); 2] =
    [("manual", cc_lang::Text::new("ClockCycleIDE", "ClockCycleIDE")), ("hardware", cc_lang::s!("The C64's hardware"))];

const STYLE: &str = "
:root { color-scheme: light dark; --line: #8884; --quiet: #888; }
body { margin: 0; font: 16px/1.55 'Segoe UI', system-ui, sans-serif; }
main { max-width: 860px; margin: 0 auto; padding: 24px 28px 80px; }
h1, h2, h3 { line-height: 1.25; margin: 1.6em 0 0.5em; }
h1 { margin-top: 0.4em; }
h2 { border-bottom: 1px solid var(--line); padding-bottom: 4px; }
img { max-width: 100%; image-rendering: pixelated; }
code { font: 0.9em 'Cascadia Mono', Consolas, monospace; background: #8882; padding: 1px 4px; border-radius: 3px; }
pre { background: #8881; border: 1px solid var(--line); border-radius: 6px; padding: 10px 12px; overflow-x: auto; }
pre code { background: none; padding: 0; }
table { border-collapse: collapse; margin: 12px 0; }
th, td { border: 1px solid var(--line); padding: 4px 10px; text-align: left; vertical-align: top; }
th { background: #8882; }
kbd { font: 0.85em 'Segoe UI', sans-serif; border: 1px solid var(--line); border-bottom-width: 2px; border-radius: 4px; padding: 0 5px; }
a { color: #3b82f6; }
blockquote { margin: 14px 0; padding: 4px 16px; border-left: 4px solid var(--line); }
blockquote[class] { border-radius: 0 6px 6px 0; background: #8881; }
.markdown-alert-note { border-color: #3b82f6; }
.markdown-alert-tip { border-color: #22a35a; }
.markdown-alert-important { border-color: #8b5cf6; }
.markdown-alert-warning { border-color: #d29922; }
.markdown-alert-caution { border-color: #e5534b; }
";

/// The name GitHub gives a heading, so that `[...](#the-debugger)` works here too: small letters, spaces as
/// `-`, other signs left out.
pub fn anchor(text: &str) -> String {
    text.trim()
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            _ => None,
        })
        .collect()
}

/// A Markdown file as a page of its own. Its pictures and links are found in `base`, the folder of the file.
pub fn page(title: &str, markdown: &str, base: &str, german: bool) -> String {
    let body = html_of(markdown, true, &|_| None);
    let title = escape(title);
    let base = escape(base);
    let lang = if german { "de" } else { "en" };
    format!(
        "<!DOCTYPE html>\n<html lang=\"{lang}\"><head><meta charset=\"utf-8\"><title>{title}</title><base href=\"{base}\">\
         <meta name=\"viewport\" content=\"width=device-width\"><style>{STYLE}</style></head>\n<body><main>\n{body}</main></body></html>\n"
    )
}

/// Markdown as HTML, for a part of the window: HTML in the text is shown as text, not obeyed.
pub fn fragment(markdown: &str) -> String {
    html_of(markdown, false, &|_| None)
}

/// The biggest picture that a Markdown file in the editor shows.
const PICTURE_MAX: u64 = 8 << 20;

/// A Markdown file of the project as the editor shows it: HTML in the text is text, and its pictures come along
/// inside the page, as the window may not read files. Only pictures in the file's folder and below are shown.
pub fn document(markdown: &str, file: &Path) -> String {
    let folder = file.parent().and_then(|f| f.canonicalize().ok());
    html_of(markdown, false, &|src| {
        let folder = folder.as_ref()?;
        if src.contains(':') || src.starts_with('/') || src.starts_with('\\') {
            return None;
        }
        let path = folder.join(src.split(['#', '?']).next()?).canonicalize().ok()?;
        let kind = match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
            "png" => "image/png",
            "svg" => "image/svg+xml",
            "gif" => "image/gif",
            "jpg" | "jpeg" => "image/jpeg",
            "webp" => "image/webp",
            _ => return None,
        };
        if !path.starts_with(folder) || std::fs::metadata(&path).ok()?.len() > PICTURE_MAX {
            return None;
        }
        Some(format!("data:{kind};base64,{}", base64(&std::fs::read(&path).ok()?)))
    })
}

fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, &b)| n | (b as u32) << (16 - 8 * i));
        for i in 0..4 {
            out.push(if i <= chunk.len() { ABC[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

/// `picture` gives the address of a picture in the text, or None: then only its words are shown.
fn html_of(markdown: &str, raw: bool, picture: &dyn Fn(&str) -> Option<String>) -> String {
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_GFM;
    let mut shown = true;
    let events: Vec<Event> = Parser::new_ext(markdown, options)
        .filter_map(|e| match e {
            Event::Html(h) | Event::InlineHtml(h) if !raw => Some(Event::Text(h)),
            Event::Start(Tag::Image { link_type, dest_url, title, id }) if !raw => match picture(&dest_url) {
                Some(url) => Some(Event::Start(Tag::Image { link_type, dest_url: url.into(), title, id })),
                // Its description stays as text.
                None => {
                    shown = false;
                    None
                }
            },
            Event::End(TagEnd::Image) if !shown => {
                shown = true;
                None
            }
            e => Some(e),
        })
        .collect();
    // Each heading gets the id that GitHub would give it; the same name twice gets -1, -2 ...
    let mut used = std::collections::HashMap::<String, usize>::new();
    let mut out = Vec::with_capacity(events.len());
    let mut i = 0;
    while i < events.len() {
        if let Event::Start(Tag::Heading { level, id: None, classes, attrs }) = &events[i] {
            let end = events[i..].iter().position(|e| matches!(e, Event::End(TagEnd::Heading(_)))).map_or(events.len(), |n| i + n);
            let text: String = events[i + 1..end]
                .iter()
                .filter_map(|e| match e {
                    Event::Text(t) | Event::Code(t) => Some(t.as_ref()),
                    _ => None,
                })
                .collect();
            let mut id = anchor(&text);
            let n = used.entry(id.clone()).or_default();
            if *n > 0 {
                id = format!("{id}-{n}");
            }
            *n += 1;
            out.push(Event::Start(Tag::Heading { level: *level, id: Some(CowStr::from(id)), classes: classes.clone(), attrs: attrs.clone() }));
        } else {
            out.push(events[i].clone());
        }
        i += 1;
    }
    let mut body = String::new();
    html::push_html(&mut body, out.into_iter());
    body
}

/// Tests mustn't open windows on somebody's screen: with `CLOCKCYCLE_EXPLORER_LOG` set, what File Explorer or the
/// browser would show goes into that file, one line each, and nothing opens.
pub fn logged(what: &Path) -> Option<Result<(), String>> {
    use std::io::Write;
    let log = std::env::var_os("CLOCKCYCLE_EXPLORER_LOG")?;
    let file = std::fs::OpenOptions::new().create(true).append(true).open(&log);
    Some(file.and_then(|mut f| writeln!(f, "{}", what.display())).map_err(|e| e.to_string()))
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;").replace('>', "&gt;")
}

/// A folder as a `file:` address that ends in `/`, for `<base>`.
pub fn folder_url(dir: &Path) -> String {
    let text = dir.to_string_lossy().replace('\\', "/");
    let text = text.trim_end_matches('/');
    // \\wsl.localhost\... and other shares: file://wsl.localhost/...
    let address = match text.strip_prefix("//") {
        Some(share) => format!("file://{share}/"),
        None if text.starts_with('/') => format!("file://{text}/"),
        None => format!("file:///{text}/"),
    };
    address.replace(' ', "%20").replace('#', "%23")
}

/// Writes the page of a book into `cache` and gives its file. `resources` holds `help/<book>/README.md`, and
/// `README.de.md` in German.
pub fn write_book(book: &str, resources: &Path, cache: &Path, german: bool) -> Result<PathBuf, String> {
    let (_, title) = BOOKS.iter().find(|(b, _)| *b == book).ok_or_else(|| cc_lang::t!("no help called {book}"))?;
    let title = if german { title.german } else { title.english };
    let folder = resources.join("help").join(book);
    let file = folder.join(if german { "README.de.md" } else { "README.md" });
    let markdown = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    std::fs::create_dir_all(cache).map_err(|e| format!("{}: {e}", cache.display()))?;
    let out = cache.join(format!("{book}.{}.html", if german { "de" } else { "en" }));
    std::fs::write(&out, page(title, &markdown, &folder_url(&folder), german)).map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(out)
}

/// Opens a page in the browser that Windows uses for it.
pub fn show(file: &Path) -> Result<(), String> {
    if let Some(logged) = logged(file) {
        return logged;
    }
    // explorer.exe answers 1 also when all went well.
    std::process::Command::new("explorer.exe").arg(file).spawn().map(drop).map_err(|e| cc_lang::t!("cannot open {}: {e}", file.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headings_get_githubs_names() {
        assert_eq!(anchor("The debugger"), "the-debugger");
        assert_eq!(anchor("Keys in the sprite editor"), "keys-in-the-sprite-editor");
        assert_eq!(anchor("The file `project.toml`"), "the-file-projecttoml");
        let p = page("T", "# A & B\n\n## Keys\n\n## Keys\n\n[up](#keys)\n\n| a | b |\n|---|---|\n| 1 | 2 |\n", "file:///C:/x/", false);
        assert!(p.contains("<html lang=\"en\">"), "{p}");
        assert!(p.contains("<h1 id=\"a--b\">A &amp; B</h1>"), "{p}");
        assert!(p.contains("<h2 id=\"keys\">") && p.contains("<h2 id=\"keys-1\">"), "{p}");
        assert!(p.contains("<a href=\"#keys\">up</a>") && p.contains("<table>"), "{p}");
        assert!(p.contains("<base href=\"file:///C:/x/\">"), "{p}");
    }

    #[test]
    fn html_in_a_lesson_is_text() {
        let f = fragment("Hello <script>x()</script> **you**\n\n<img src=x onerror=y>\n");
        assert!(!f.contains("<script") && !f.contains("<img"), "{f}");
        assert!(f.contains("&lt;script&gt;") && f.contains("<strong>you</strong>"), "{f}");
    }

    #[test]
    fn a_document_brings_its_own_pictures_only() {
        assert_eq!([base64(b""), base64(b"f"), base64(b"fo"), base64(b"foo"), base64(b"foob")], ["", "Zg==", "Zm8=", "Zm9v", "Zm9vYg=="]);
        let dir = tempfile::tempdir().unwrap();
        let inner = dir.path().join("project");
        std::fs::create_dir_all(inner.join("pictures")).unwrap();
        std::fs::write(inner.join("pictures/a.svg"), "<svg/>").unwrap();
        std::fs::write(inner.join("b.png"), [0x89, b'P', b'N', b'G']).unwrap();
        std::fs::write(dir.path().join("secret.png"), [1, 2, 3]).unwrap();
        let text = "# T\n\n![first](pictures/a.svg \"t\") ![second](b.png)\n![outside](../secret.png) ![far](https://x.org/y.png) \
                    ![none](c.png)\n\n> [!TIP]\n> Try it.\n\n<script>x()</script>\n";
        let html = document(text, &inner.join("README.md"));
        assert!(html.contains(&format!("src=\"data:image/svg+xml;base64,{}\" alt=\"first\" title=\"t\"", base64(b"<svg/>"))), "{html}");
        assert!(html.contains("src=\"data:image/png;base64,iVBORw==\" alt=\"second\""), "{html}");
        assert_eq!(html.matches("<img").count(), 2, "{html}");
        assert!(html.contains("outside") && html.contains("far") && html.contains("none"), "the words stay: {html}");
        assert!(html.contains("<blockquote class=\"markdown-alert-tip\">") && html.contains("&lt;script&gt;"), "{html}");
    }

    #[test]
    fn folders_as_addresses() {
        assert_eq!(folder_url(Path::new(r"C:\Program Files\ClockCycleIDE\help\manual")), "file:///C:/Program%20Files/ClockCycleIDE/help/manual/");
        assert_eq!(folder_url(Path::new(r"\\wsl.localhost\Ubuntu-24.04\home\x\doc\")), "file://wsl.localhost/Ubuntu-24.04/home/x/doc/");
    }

    /// The books the installer brings, from the repository, in both languages.
    #[test]
    fn every_book_becomes_a_page() {
        let resources = tempfile::tempdir().unwrap();
        let cache = tempfile::tempdir().unwrap();
        let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
        for (book, _) in BOOKS {
            let to = resources.path().join("help").join(book);
            std::fs::create_dir_all(&to).unwrap();
            for file in ["README.md", "README.de.md"] {
                std::fs::copy(docs.join(book).join(file), to.join(file)).unwrap();
            }
            for german in [false, true] {
                let page = std::fs::read_to_string(write_book(book, resources.path(), cache.path(), german).unwrap()).unwrap();
                assert!(page.contains("<h1 id="), "{book}");
                assert!(page.contains(if german { "<html lang=\"de\">" } else { "<html lang=\"en\">" }), "{book}");
                // Every link to a heading has one.
                for link in page.split("href=\"#").skip(1) {
                    let name = &link[..link.find('"').unwrap()];
                    assert!(page.contains(&format!("id=\"{name}\"")), "{book}, German {german}: no heading for #{name}");
                }
            }
        }
    }

    /// The German books have what the English ones have: the same headings, one for one, and the same pictures,
    /// the German one's from `pictures/de/` where the IDE is seen in German. Each picture is there.
    #[test]
    fn every_book_is_translated() {
        let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
        fn outline(text: &str) -> (Vec<usize>, Vec<&str>) {
            let mut fenced = false;
            let mut levels = vec![];
            for line in text.lines() {
                if line.starts_with("```") {
                    fenced = !fenced;
                } else if !fenced && line.starts_with('#') {
                    levels.push(line.chars().take_while(|&c| c == '#').count());
                }
            }
            let mut pictures: Vec<&str> = text.split("](").skip(1).filter_map(|l| l.split(')').next()).filter(|l| l.starts_with("pictures/")).collect();
            pictures.sort_unstable();
            (levels, pictures)
        }
        for (book, _) in BOOKS {
            let read = |f: &str| std::fs::read_to_string(docs.join(book).join(f)).unwrap();
            let (english, german) = (read("README.md"), read("README.de.md"));
            let (english, german) = (outline(&english), outline(&german));
            assert_eq!(english.0, german.0, "{book}: the headings differ");
            for p in english.1.iter().chain(&german.1) {
                assert!(docs.join(book).join(p).is_file(), "{book}: {p} isn't there");
            }
            let mut shown: Vec<String> = german.1.iter().map(|p| p.replacen("pictures/de/", "pictures/", 1)).collect();
            shown.sort_unstable();
            assert_eq!(english.1, shown, "{book}: the pictures differ");
        }
    }
}
