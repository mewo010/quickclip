//! Parse the answer from catbox.moe. The body of a good upload is the direct
//! link and nothing else.

/// Returns the link, or the real error text from the server.
pub fn parse_response(status: u16, body: &str) -> Result<String, String> {
    let text = body.trim();

    if !(200..300).contains(&status) {
        return Err(failure_text(status, text));
    }
    if text.is_empty() {
        return Err(format!(
            "Upload failed. The server answered HTTP {status} with an empty body."
        ));
    }
    let too_big = text.len() > 2048;
    let has_space = text.chars().any(char::is_whitespace);
    let is_link = text.starts_with("https://") || text.starts_with("http://");
    if too_big || has_space || !is_link {
        return Err(failure_text(status, text));
    }

    Ok(text.to_string())
}

fn failure_text(status: u16, text: &str) -> String {
    let shown: String = text.chars().take(300).collect();
    if shown.is_empty() {
        format!("Upload failed. The server answered HTTP {status} and sent no text.")
    } else {
        format!("Upload failed. The server answered HTTP {status}: {shown}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_link() {
        let url = parse_response(200, "https://files.catbox.moe/abc123.mp4\n").expect("link");
        assert_eq!(url, "https://files.catbox.moe/abc123.mp4");
    }

    #[test]
    fn shows_the_server_error() {
        let error = parse_response(200, "File too large").expect_err("error");
        assert!(error.contains("File too large"));
        assert!(error.contains("HTTP 200"));
    }

    #[test]
    fn shows_the_error_status() {
        let error = parse_response(503, "Service Unavailable").expect_err("error");
        assert!(error.contains("HTTP 503"));
        assert!(error.contains("Service Unavailable"));
    }

    #[test]
    fn rejects_an_empty_body() {
        let error = parse_response(200, "   ").expect_err("error");
        assert!(error.contains("empty"));
    }

    #[test]
    fn rejects_two_links() {
        assert!(parse_response(200, "https://a.example/x\nhttps://b.example/y").is_err());
    }

    #[test]
    fn rejects_a_long_body() {
        let body = format!("https://example.com/{}", "a".repeat(3000));
        assert!(parse_response(200, &body).is_err());
    }
}
