//! File names for saved clips.

/// Make a name like `clip_2026-12-13_22-00-00.mp4`.
pub fn clip_file_name(
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
    extension: &str,
) -> String {
    let ext = clean_extension(extension);
    format!("clip_{year:04}-{month:02}-{day:02}_{hour:02}-{minute:02}-{second:02}.{ext}")
}

/// Keep the extension simple and lower case. Fall back to `mp4`.
pub fn clean_extension(extension: &str) -> String {
    let ext = extension
        .trim()
        .trim_start_matches('.')
        .to_ascii_lowercase();
    let ok = !ext.is_empty() && ext.len() <= 5 && ext.chars().all(|c| c.is_ascii_alphanumeric());
    if ok {
        ext
    } else {
        String::from("mp4")
    }
}

/// Add `_1`, `_2` and so on until the name is free.
pub fn unique_file_name(name: &str, exists: impl Fn(&str) -> bool) -> String {
    if !exists(name) {
        return name.to_string();
    }
    let (stem, ext) = match name.rsplit_once('.') {
        Some((stem, ext)) => (stem, format!(".{ext}")),
        None => (name, String::new()),
    };
    let mut index = 1u32;
    loop {
        let candidate = format!("{stem}_{index}{ext}");
        if !exists(&candidate) {
            return candidate;
        }
        index += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn pads_the_date_and_time() {
        let name = clip_file_name(2026, 1, 2, 3, 4, 5, "mp4");
        assert_eq!(name, "clip_2026-01-02_03-04-05.mp4");
    }

    #[test]
    fn keeps_a_full_date() {
        let name = clip_file_name(2026, 12, 13, 22, 0, 9, "mkv");
        assert_eq!(name, "clip_2026-12-13_22-00-09.mkv");
    }

    #[test]
    fn lowers_the_extension() {
        assert_eq!(clean_extension("MP4"), "mp4");
        assert_eq!(clean_extension(".mkv"), "mkv");
    }

    #[test]
    fn replaces_a_strange_extension() {
        assert_eq!(clean_extension(""), "mp4");
        assert_eq!(clean_extension("ta/../x"), "mp4");
        assert_eq!(clean_extension("longer"), "mp4");
    }

    #[test]
    fn adds_a_number_when_the_name_is_taken() {
        let taken: HashSet<String> = ["clip.mp4", "clip_1.mp4"]
            .iter()
            .map(|name| name.to_string())
            .collect();
        let name = unique_file_name("clip.mp4", |candidate| taken.contains(candidate));
        assert_eq!(name, "clip_2.mp4");
    }

    #[test]
    fn keeps_the_name_when_it_is_free() {
        let name = unique_file_name("clip.mp4", |_| false);
        assert_eq!(name, "clip.mp4");
    }
}
