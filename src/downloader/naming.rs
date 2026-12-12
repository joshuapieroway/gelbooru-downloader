//! Filename and folder templates for downloaded posts.
//!
//! Templates use `{placeholder}` substitutions and `/` as the folder
//! separator. Values are sanitized before they touch the filesystem, so a tag
//! containing `../` cannot escape the configured download directory.

use crate::api::models::Post;
use crate::utils::paths::sanitize_filename;
use std::path::{Path, PathBuf};

/// The default keeps the historical `<id>_<md5>.<ext>` names, with an optional
/// sort prefix when the caller asked for a particular ordering.
pub const DEFAULT_FILENAME_TEMPLATE: &str = "{sort_prefix}{id}_{md5}.{ext}";

struct NamingContext<'a> {
    post: &'a Post,
    sort_prefix: &'a str,
    include_series_in_character: bool,
}

impl NamingContext<'_> {
    fn value(&self, key: &str) -> String {
        let post = self.post;
        match key {
            "id" => post.id.to_string(),
            // The legacy filename sanitized only the md5 field, so an empty
            // hash produced `9_file.png` rather than `9_.png`.
            "md5" => sanitize_filename(&post.md5),
            "ext" => effective_extension(post),
            "rating" => post.rating.clone(),
            // Filename templates sort ascending, so the default score form is
            // the inverted, fixed-width value that puts the highest score
            // first. `{score_raw}` keeps the literal number.
            "score" => descending_score(post.score),
            "score_desc" => descending_score(post.score),
            "score_raw" => post.score.to_string(),
            "width" => post.width.to_string(),
            "height" => post.height.to_string(),
            "artist" => first_tag_value(&post.tags, "artist:"),
            "copyright" => first_tag_value(&post.tags, "copyright:"),
            "character" => extract_character_name(&post.tags, self.include_series_in_character),
            "meta" => first_tag_value(&post.tags, "meta:"),
            "title" => post.title.clone(),
            "source" => source_host(&post.source),
            "tag_count" => post.tags.split_whitespace().count().to_string(),
            "year" => post
                .created_at
                .get(0..4)
                .filter(|year| year.chars().all(|c| c.is_ascii_digit()))
                .unwrap_or_default()
                .to_string(),
            "sort_prefix" => self.sort_prefix.to_string(),
            _ => String::new(),
        }
    }
}

/// Build the final path for a post below `dir`.
pub fn output_path(
    dir: &Path,
    post: &Post,
    filename_template: &str,
    folder_template: &str,
    sort_prefix: &str,
    include_series_in_character: bool,
) -> PathBuf {
    let ctx = NamingContext {
        post,
        sort_prefix,
        include_series_in_character,
    };
    let mut path = dir.to_path_buf();

    for segment in folder_template.split('/') {
        let segment = render(segment, &ctx);
        let segment = segment.trim();
        if segment.is_empty() || segment == "." || segment == ".." {
            continue;
        }
        path.push(sanitize_filename(segment));
    }

    let mut filename = render(filename_template, &ctx);
    let stem_is_named = match filename.rsplit_once('.') {
        Some((stem, _)) => stem.chars().any(char::is_alphanumeric),
        None => filename.chars().any(char::is_alphanumeric),
    };
    if !stem_is_named {
        if !filename_template.trim().is_empty() {
            tracing::warn!(
                template = %filename_template,
                "filename template expanded to an empty name; using the default template"
            );
        }
        filename = render(DEFAULT_FILENAME_TEMPLATE, &ctx);
    }
    if Path::new(&filename).extension().is_none() {
        let ext = effective_extension(post);
        if !ext.is_empty() {
            filename.push('.');
            filename.push_str(&ext);
        }
    }
    path.push(sanitize_filename(&filename));
    path
}

fn render(template: &str, ctx: &NamingContext<'_>) -> String {
    let chars: Vec<char> = template.chars().collect();
    let mut out = String::new();
    let mut i = 0;

    while i < chars.len() {
        match chars[i] {
            '{' if chars.get(i + 1) == Some(&'{') => {
                out.push('{');
                i += 2;
            }
            '}' if chars.get(i + 1) == Some(&'}') => {
                out.push('}');
                i += 2;
            }
            '{' => {
                if let Some(offset) = chars[i + 1..].iter().position(|&c| c == '}') {
                    let key: String = chars[i + 1..i + 1 + offset].iter().collect();
                    out.push_str(&ctx.value(key.trim()));
                    i += offset + 2;
                } else {
                    out.push('{');
                    i += 1;
                }
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }

    out
}

/// Zero-padded, inverted score so ascending filename order lists the highest
/// score first. The result always has 10 digits; scores beyond the offset are
/// clamped so the width cannot change.
fn descending_score(score: i64) -> String {
    const OFFSET: i64 = 1_000_000_000;
    let inverted = OFFSET.saturating_sub(score.clamp(-OFFSET, OFFSET));
    format!("{inverted:010}")
}

fn first_tag_value(tags: &str, prefix: &str) -> String {
    tags.split_whitespace()
        .find_map(|tag| tag.strip_prefix(prefix))
        .unwrap_or_default()
        .to_string()
}

/// Find the first "character-like" tag, preferring `character:` namespace
/// tags but falling back to tags matching the pattern `name_(something)`
/// which is common for characters from games/anime that don't use namespaces.
fn extract_character_name(tags: &str, include_series: bool) -> String {
    // First, try the character: namespace (standard Gelbooru convention)
    let from_namespace = first_tag_value(tags, "character:");
    if !from_namespace.is_empty() {
        if include_series {
            let series = first_tag_value(tags, "copyright:");
            if !series.is_empty() {
                return format!(
                    "{} ({})",
                    from_namespace.replace('_', " "),
                    series.replace('_', " ")
                );
            }
        }
        return from_namespace;
    }

    // Fall back to tags like "tangtang_(arknights)", "fluorite_(arknights)"
    // These are common for characters when namespace tagging isn't used.
    // A tag is a candidate only if it has a non-empty name before "_(" and a
    // non-empty, closed parenthesised suffix. Malformed tags (no ")") are
    // skipped so they cannot shadow a later well-formed tag.
    fn from_pattern(tag: &str) -> Option<String> {
        let pos = tag.find("_(")?;
        let name = &tag[..pos];
        if name.is_empty() {
            return None;
        }
        let after = &tag[pos + 2..];
        let close = after.find(')')?;
        let inner = &after[..close];
        if inner.is_empty() {
            return None;
        }
        Some(format!(
            "{} ({})",
            name.replace('_', " "),
            inner.replace('_', " ")
        ))
    }

    tags.split_whitespace()
        .find_map(from_pattern)
        .unwrap_or_default()
}

fn effective_extension(post: &Post) -> String {
    let ext = post.extension();
    if ext.is_empty() {
        "jpg".to_string()
    } else {
        ext
    }
}

fn source_host(source: &str) -> String {
    url::Url::parse(source)
        .ok()
        .and_then(|url| url.host_str().map(str::to_string))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn post() -> Post {
        Post {
            id: 42,
            md5: "abc123".to_string(),
            rating: "safe".to_string(),
            score: 12,
            width: 1920,
            height: 1080,
            tags: "artist:some_artist copyright:series character:hero general".to_string(),
            created_at: "2024-05-06 07:08:09".to_string(),
            source: "https://www.pixiv.net/artworks/1".to_string(),
            file_url: "https://img.example/42.jpg".to_string(),
            ..Post::default()
        }
    }

    #[test]
    fn default_template_matches_the_old_filename() {
        let post = post();
        assert_eq!(
            output_path(
                Path::new("/tmp"),
                &post,
                DEFAULT_FILENAME_TEMPLATE,
                "",
                "",
                false
            ),
            PathBuf::from("/tmp/42_abc123.jpg")
        );
        assert_eq!(
            output_path(
                Path::new("/tmp"),
                &post,
                DEFAULT_FILENAME_TEMPLATE,
                "",
                "0001_",
                false,
            ),
            PathBuf::from("/tmp/0001_42_abc123.jpg")
        );
    }

    #[test]
    fn placeholders_and_folders_are_rendered() {
        let post = post();
        let path = output_path(
            Path::new("/tmp"),
            &post,
            "{artist}_{id}_{year}.{ext}",
            "{rating}/{copyright}",
            "",
            false,
        );
        assert_eq!(
            path,
            PathBuf::from("/tmp/safe/series/some_artist_42_2024.jpg")
        );
    }

    #[test]
    fn folder_templates_cannot_escape_the_output_directory() {
        let post = post();
        let path = output_path(
            Path::new("/tmp/library"),
            &post,
            "{id}.{ext}",
            "../../{rating}",
            "",
            false,
        );
        assert_eq!(path, PathBuf::from("/tmp/library/safe/42.jpg"));
        assert!(path.starts_with("/tmp/library"));
    }

    #[test]
    fn a_missing_extension_is_added() {
        let post = post();
        assert_eq!(
            output_path(Path::new("/tmp"), &post, "{id}", "", "", false),
            PathBuf::from("/tmp/42.jpg")
        );
    }

    #[test]
    fn empty_and_unknown_values_do_not_break_the_name() {
        let post = Post::default();
        let path = output_path(
            Path::new("/tmp"),
            &post,
            "{unknown}_{id}_{md5}.{ext}",
            "{artist}/{rating}",
            "",
            false,
        );
        assert_eq!(path, PathBuf::from("/tmp/_0_file.jpg"));

        assert_eq!(
            output_path(Path::new("/tmp"), &post, "", "", "", false),
            PathBuf::from("/tmp/0_file.jpg")
        );
    }

    #[test]
    fn a_template_that_expands_to_an_empty_name_uses_the_default() {
        let post = Post::default();
        for template in ["{artist}_{character}.{ext}", "{artist}.{ext}", "{unknown}"] {
            assert_eq!(
                output_path(Path::new("/tmp"), &post, template, "", "", false),
                PathBuf::from("/tmp/0_file.jpg"),
                "{template}"
            );
        }
    }

    #[test]
    fn escaped_braces_are_literal() {
        let post = post();
        let ctx = NamingContext {
            post: &post,
            sort_prefix: "",
            include_series_in_character: false,
        };
        assert_eq!(render("{{{id}}}.{ext}", &ctx), "{42}.jpg");
    }

    #[test]
    fn score_desc_lists_the_highest_score_first() {
        let mut names = [
            descending_score(2),
            descending_score(100),
            descending_score(0),
            descending_score(-5),
        ];
        names.sort();
        assert_eq!(
            names,
            [
                descending_score(100),
                descending_score(2),
                descending_score(0),
                descending_score(-5),
            ]
        );
        assert!(names.iter().all(|name| name.len() == 10));
    }

    #[test]
    fn score_is_descending_by_default_in_a_template() {
        let post = post();
        assert_eq!(
            output_path(
                Path::new("/tmp"),
                &post,
                "{score}_{id}.{ext}",
                "",
                "",
                false
            ),
            PathBuf::from("/tmp/0999999988_42.jpg")
        );
        assert_eq!(
            output_path(
                Path::new("/tmp"),
                &post,
                "{score_desc}_{score_raw}_{id}.{ext}",
                "",
                "",
                false,
            ),
            PathBuf::from("/tmp/0999999988_12_42.jpg")
        );
    }

    #[test]
    fn character_namespace_taken_preference_over_pattern() {
        // Post with both character: namespace and pattern-style tag
        let post = Post {
            tags: "character:hero tangtang_(arknights) fluorite_(arknights)".to_string(),
            ..Post::default()
        };
        let ctx = NamingContext {
            post: &post,
            sort_prefix: "",
            include_series_in_character: false,
        };
        assert_eq!(ctx.value("character"), "hero");
    }

    #[test]
    fn character_pattern_extraction_for_non_namespace_tags() {
        // Arknights-style tags without character: namespace
        let post = Post {
            tags: "tangtang_(arknights) fluorite_(arknights) arknights:_endfield".to_string(),
            ..Post::default()
        };
        let ctx = NamingContext {
            post: &post,
            sort_prefix: "",
            include_series_in_character: false,
        };
        // Should extract "tangtang (arknights)" as the character name
        assert_eq!(ctx.value("character"), "tangtang (arknights)");
    }

    #[test]
    fn character_include_series_appends_copyright() {
        let post = Post {
            tags: "character:hero copyright:my_series".to_string(),
            ..Post::default()
        };
        let ctx = NamingContext {
            post: &post,
            sort_prefix: "",
            include_series_in_character: true,
        };
        assert_eq!(ctx.value("character"), "hero (my series)");
        let ctx2 = NamingContext {
            post: &post,
            sort_prefix: "",
            include_series_in_character: false,
        };
        assert_eq!(ctx2.value("character"), "hero");
    }

    #[test]
    fn character_empty_when_no_match() {
        // No character tags at all
        let post = Post {
            tags: "splatoon arknights endfield".to_string(),
            ..Post::default()
        };
        let ctx = NamingContext {
            post: &post,
            sort_prefix: "",
            include_series_in_character: false,
        };
        assert_eq!(ctx.value("character"), "");
    }

    #[test]
    fn output_path_with_character_pattern_folder() {
        // Post with character pattern tag
        let post = Post {
            id: 42,
            rating: "sensitive".to_string(),
            score: 5,
            md5: "abc123".to_string(),
            tags: "tangtang_(arknights) arknights:_endfield".to_string(),
            ..Post::default()
        };
        let path = output_path(
            Path::new("/tmp"),
            &post,
            "{score}_{id}.{ext}",
            "{character}/{rating}",
            "",
            false,
        );
        // Character extracted as "tangtang (arknights)", sanitized to
        // "tangtang__arknights_" (spaces/parens -> underscores).
        // Rating: "sensitive". Filename: descending score (5) + _42.jpg.
        let s = path.to_string_lossy();
        assert!(
            s.starts_with("/tmp/tangtang__arknights_/sensitive/"),
            "path: {}",
            s
        );
        assert!(s.ends_with("_42.jpg"), "path: {}", s);
    }

    #[test]
    fn output_path_with_character_namespace_folder() {
        let post = Post {
            id: 7,
            rating: "general".to_string(),
            score: 10,
            md5: "deadbeef".to_string(),
            tags: "character:hero artist:someone copyright:series".to_string(),
            ..Post::default()
        };
        let path = output_path(
            Path::new("/tmp"),
            &post,
            "{id}_{md5}.{ext}",
            "{character}/{rating}",
            "",
            false,
        );
        let s = path.to_string_lossy();
        assert!(s.starts_with("/tmp/hero/general/"), "path: {}", s);
    }

    #[test]
    fn output_path_character_empty_skips_segment() {
        // No character tag -> character segment is empty -> skipped.
        let post = Post {
            id: 9,
            rating: "questionable".to_string(),
            md5: "cafe".to_string(),
            tags: "splatoon arknights".to_string(),
            ..Post::default()
        };
        let path = output_path(
            Path::new("/tmp"),
            &post,
            "{id}_{md5}.{ext}",
            "{character}/{rating}",
            "",
            false,
        );
        let s = path.to_string_lossy();
        // character empty -> segment skipped, so path is /tmp/<rating>/...
        assert!(s.starts_with("/tmp/questionable/"), "path: {}", s);
    }

    #[test]
    fn character_extraction_prefers_namespace() {
        let post = Post {
            tags: "character:zero two_(nier) general".to_string(),
            ..Post::default()
        };
        let ctx = NamingContext {
            post: &post,
            sort_prefix: "",
            include_series_in_character: false,
        };
        assert_eq!(ctx.value("character"), "zero");
    }

    #[test]
    fn character_extraction_handles_multiple_patterns() {
        // First well-formed pattern wins.
        let post = Post {
            tags: "alpha_(series) beta_(other)".to_string(),
            ..Post::default()
        };
        let ctx = NamingContext {
            post: &post,
            sort_prefix: "",
            include_series_in_character: false,
        };
        assert_eq!(ctx.value("character"), "alpha (series)");
    }

    #[test]
    fn character_malformed_tags_do_not_shadow_later_match() {
        // A tag with "_(" but no closing ")" must not stop the search; the
        // next well-formed pattern tag should win.
        let post = Post {
            tags: "foo_(bar tangtang_(arknights)".to_string(),
            ..Post::default()
        };
        let ctx = NamingContext {
            post: &post,
            sort_prefix: "",
            include_series_in_character: false,
        };
        assert_eq!(ctx.value("character"), "tangtang (arknights)");
    }

    #[test]
    fn character_empty_parts_are_skipped() {
        let post = Post {
            tags: "_(arknights) tangtang_() good_(series)".to_string(),
            ..Post::default()
        };
        let ctx = NamingContext {
            post: &post,
            sort_prefix: "",
            include_series_in_character: false,
        };
        assert_eq!(ctx.value("character"), "good (series)");
    }
}
