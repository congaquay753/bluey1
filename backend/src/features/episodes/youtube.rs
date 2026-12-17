//! Lấy ID video YouTube từ link do người nhập nội dung dán vào. Chỉ dùng thư viện chuẩn.

/// Trả ID (11 ký tự `[A-Za-z0-9_-]`) nếu `url` là link video YouTube, ngược lại `None`.
///
/// Nhận: `youtube.com/watch?v=ID` (kể cả `m.` và tham số thừa như `&list=`), `youtu.be/ID`,
/// `youtube.com/embed/ID`, `youtube.com/shorts/ID`, `youtube-nocookie.com/embed/ID`.
pub fn youtube_id(url: &str) -> Option<String> {
    let url = url.trim();
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let rest = rest.split('#').next().unwrap_or_default();
    let (host, path_and_query) = rest.split_once('/').unwrap_or((rest, ""));
    let host = host.strip_prefix("www.").unwrap_or(host);
    let (path, query) = path_and_query
        .split_once('?')
        .unwrap_or((path_and_query, ""));

    let candidate = match host {
        "youtu.be" => first_segment(path),
        "youtube.com" | "m.youtube.com" => {
            if path == "watch" {
                query.split('&').find_map(|pair| pair.strip_prefix("v="))
            } else {
                path.strip_prefix("embed/")
                    .or_else(|| path.strip_prefix("shorts/"))
                    .and_then(first_segment)
            }
        }
        "youtube-nocookie.com" => path.strip_prefix("embed/").and_then(first_segment),
        _ => None,
    }?;

    is_valid_id(candidate).then(|| candidate.to_string())
}

fn first_segment(path: &str) -> Option<&str> {
    path.split('/').next()
}

fn is_valid_id(id: &str) -> bool {
    id.len() == 11
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

#[cfg(test)]
mod tests {
    use super::youtube_id;

    const ID: &str = "79kAGBWc18w";

    fn ok(url: &str) {
        assert_eq!(youtube_id(url).as_deref(), Some(ID), "url: {url}");
    }

    fn none(url: &str) {
        assert_eq!(youtube_id(url), None, "url: {url}");
    }

    #[test]
    fn accepts_watch_links_with_extra_params() {
        ok("https://www.youtube.com/watch?v=79kAGBWc18w&list=RD79kAGBWc18w");
        ok("https://youtube.com/watch?v=79kAGBWc18w");
        ok("https://www.youtube.com/watch?feature=share&v=79kAGBWc18w&t=42");
        ok("http://m.youtube.com/watch?v=79kAGBWc18w");
        ok("  https://www.youtube.com/watch?v=79kAGBWc18w#comments  ");
    }

    #[test]
    fn accepts_short_embed_and_shorts_links() {
        ok("https://youtu.be/79kAGBWc18w");
        ok("https://youtu.be/79kAGBWc18w?si=abc123");
        ok("https://www.youtube.com/embed/79kAGBWc18w");
        ok("https://www.youtube-nocookie.com/embed/79kAGBWc18w?rel=0");
        ok("https://youtube.com/shorts/79kAGBWc18w");
    }

    #[test]
    fn rejects_other_hosts() {
        none("https://vimeo.com/123456789");
        none("https://evil.com/watch?v=79kAGBWc18w");
        none("https://youtube.com.evil.com/watch?v=79kAGBWc18w");
        none("https://youtu.be.evil.com/79kAGBWc18w");
    }

    #[test]
    fn rejects_bad_ids_and_missing_parts() {
        none("https://youtu.be/79kAGBWc18");
        none("https://youtu.be/79kAGBWc18wX");
        none("https://youtu.be/79kAGBWc18!");
        none("https://www.youtube.com/watch?list=RD79kAGBWc18w");
        none("https://www.youtube.com/watch");
        none("https://youtu.be/");
        none("youtube.com/watch?v=79kAGBWc18w");
        none("not a url");
        none("");
    }
}
