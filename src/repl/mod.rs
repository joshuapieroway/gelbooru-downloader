use crate::api::client::GelbooruClient;
use crate::config::Config;
use crate::database::history::HistoryDb;
use crate::utils::error::Result;
use rustyline::DefaultEditor;
use std::sync::Arc;

pub struct ReplContext {
    pub config: Config,
    pub client: GelbooruClient,
    pub db: Arc<HistoryDb>,
}

/// Parse `--sort`/`--order` out of a REPL command's arguments.
///
/// Only long options are treated as flags, so a leading `-tag` exclusion stays
/// part of the search query. Both `--sort score` and `--sort=score` are
/// accepted, and unknown long options fail loudly instead of being sent to the
/// board as tags.
fn parse_search_args(
    args: &[&str],
) -> std::result::Result<(String, Option<String>, Option<String>), String> {
    let mut tags = Vec::new();
    let mut sort = None;
    let mut order = None;
    let mut i = 0;
    while i < args.len() {
        let arg = args[i];
        match arg {
            "--sort" | "--order" => {
                let value = args
                    .get(i + 1)
                    .ok_or_else(|| format!("{arg} needs a value"))?;
                if arg == "--sort" {
                    sort = Some(value.to_string());
                } else {
                    order = Some(value.to_string());
                }
                i += 2;
            }
            _ if arg.starts_with("--sort=") => {
                sort = Some(arg["--sort=".len()..].to_string());
                i += 1;
            }
            _ if arg.starts_with("--order=") => {
                order = Some(arg["--order=".len()..].to_string());
                i += 1;
            }
            _ if arg.starts_with("--") => {
                return Err(format!("unknown option: {arg}"));
            }
            _ => {
                tags.push(arg.to_string());
                i += 1;
            }
        }
    }
    if tags.is_empty() {
        return Err("missing tags or post id".to_string());
    }
    Ok((tags.join(" "), sort, order))
}

pub async fn run(ctx: ReplContext) -> Result<()> {
    let mut rl = DefaultEditor::new()
        .map_err(|e| crate::utils::error::AppError::Other(anyhow::anyhow!(e)))?;
    let _ = rl.load_history(&crate::utils::paths::data_dir().join("repl_history.txt"));
    println!("Gelbooru Downloader REPL. Type 'help' for commands, 'exit' to quit.");
    loop {
        let readline = rl.readline("gelbooru> ");
        match readline {
            Ok(line) => {
                let line = line.trim().to_string();
                if line.is_empty() {
                    continue;
                }
                let _ = rl.add_history_entry(&line);
                let parts: Vec<&str> = line.split_whitespace().collect();
                match parts.as_slice() {
                    ["exit"] | ["quit"] => break,
                    ["help"] => {
                        println!(
                            "Commands: search <tags> [--sort S] [--order O], inspect <id>, download <id|tags> [--sort S] [--order O], history [query], presets, config, exit"
                        );
                        println!(
                            "Sort keys: score, id, width, height, created, date, created_at, rating. Order: asc, desc."
                        );
                    }
                    ["search", rest @ ..] => {
                        let (tags, sort, order) = match parse_search_args(rest) {
                            Ok(parsed) => parsed,
                            Err(e) => {
                                println!("Error: {e}");
                                continue;
                            }
                        };
                        if let Err(e) = crate::api::search::validate_sort_order(&sort, &order) {
                            println!("Error: {e}");
                            continue;
                        }
                        println!("Searching: {}", tags);
                        match crate::api::search::search_all(
                            &ctx.client,
                            &ctx.config,
                            &crate::api::search::SearchParams {
                                tags: tags.clone(),
                                rating: None,
                                limit: ctx.config.search.default_limit,
                                page_size: ctx.config.search.page_size,
                                sort,
                                order,
                                filters: crate::filters::rules::FilterRules::default(),
                            },
                        )
                        .await
                        {
                            Ok(posts) => {
                                for p in posts.iter().take(20) {
                                    println!(
                                        "{} {} {}x{} {}",
                                        p.id, p.rating, p.width, p.height, p.file_url
                                    );
                                }
                                println!("Total: {}", posts.len());
                            }
                            Err(e) => println!("Error: {}", e),
                        }
                    }
                    ["download", rest @ ..] if !rest.is_empty() => {
                        let (target, sort, order) = match parse_search_args(rest) {
                            Ok(parsed) => parsed,
                            Err(e) => {
                                println!("Error: {e}");
                                continue;
                            }
                        };
                        if let Err(e) = crate::api::search::validate_sort_order(&sort, &order) {
                            println!("Error: {e}");
                            continue;
                        }
                        let mut engine = crate::downloader::engine::DownloadEngine::new(
                            ctx.config.clone(),
                            Some(ctx.db.clone()),
                        );
                        engine.sort = sort.clone();
                        engine.order = order.clone();
                        let out_dir = Some(ctx.config.download_dir());
                        if let Ok(id) = target.parse::<i64>() {
                            match ctx.client.get_post(id).await {
                                Ok(post) => {
                                    let outcome = engine.download_post(post, out_dir).await;
                                    println!("{}", outcome.summary());
                                }
                                Err(e) => println!("Error: {}", e),
                            }
                        } else {
                            let params = crate::api::search::SearchParams {
                                tags: target.clone(),
                                rating: None,
                                limit: ctx.config.search.default_limit,
                                page_size: ctx.config.search.page_size,
                                sort,
                                order,
                                filters: crate::filters::rules::FilterRules::default(),
                            };
                            match crate::api::search::search_all(&ctx.client, &ctx.config, &params)
                                .await
                            {
                                Ok(posts) => {
                                    let outcomes = engine.download_many(posts, out_dir, None).await;
                                    for outcome in outcomes {
                                        println!("{}", outcome.summary());
                                    }
                                }
                                Err(e) => println!("Error: {}", e),
                            }
                        }
                    }
                    ["inspect", id] => {
                        if let Ok(n) = id.parse::<i64>() {
                            match ctx.client.get_post(n).await {
                                Ok(p) => println!("{:#?}", p),
                                Err(e) => println!("Error: {}", e),
                            }
                        } else {
                            println!("invalid id");
                        }
                    }
                    ["history"] => match ctx.db.list(20, None).await {
                        Ok(recs) => {
                            for r in recs {
                                println!("{} {} {}", r.post_id, r.status, r.local_path);
                            }
                        }
                        Err(e) => println!("Error: {}", e),
                    },
                    ["history", q] => match ctx.db.list(20, Some(q.to_string())).await {
                        Ok(recs) => {
                            for r in recs {
                                println!("{} {} {}", r.post_id, r.status, r.local_path);
                            }
                        }
                        Err(e) => println!("Error: {}", e),
                    },
                    ["presets"] => {
                        let manager = crate::presets::PresetManager::new((*ctx.db).clone());
                        match manager.list().await {
                            Ok(presets) if presets.is_empty() => println!("No presets."),
                            Ok(presets) => {
                                for preset in presets {
                                    println!(
                                        "{}: {} (limit {})",
                                        preset.name, preset.tags, preset.limit
                                    );
                                }
                            }
                            Err(e) => println!("Error: {}", e),
                        }
                    }
                    ["config"] => match toml::to_string_pretty(&ctx.config) {
                        Ok(text) => print!("{text}"),
                        Err(e) => println!("Error: {}", e),
                    },
                    _ => println!("Unknown command. Type 'help'."),
                }
            }
            Err(_) => break,
        }
    }
    let _ = rl.save_history(&crate::utils::paths::data_dir().join("repl_history.txt"));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::parse_search_args;

    #[test]
    fn parses_sort_and_order_flags() {
        let (tags, sort, order) =
            parse_search_args(&["cat", "--sort", "score", "--order", "desc"]).unwrap();
        assert_eq!(tags, "cat");
        assert_eq!(sort.as_deref(), Some("score"));
        assert_eq!(order.as_deref(), Some("desc"));
    }

    #[test]
    fn supports_equals_form_and_keeps_exclusions() {
        let (tags, sort, order) =
            parse_search_args(&["-dog", "cat", "--sort=score", "--order=asc"]).unwrap();
        assert_eq!(tags, "-dog cat");
        assert_eq!(sort.as_deref(), Some("score"));
        assert_eq!(order.as_deref(), Some("asc"));
    }

    #[test]
    fn order_can_be_given_without_sort() {
        let (tags, sort, order) = parse_search_args(&["cat", "--order", "asc"]).unwrap();
        assert_eq!(tags, "cat");
        assert_eq!(sort, None);
        assert_eq!(order.as_deref(), Some("asc"));
    }

    #[test]
    fn sort_without_a_value_is_an_error() {
        let err = parse_search_args(&["cat", "--sort"]).unwrap_err();
        assert!(err.contains("--sort needs a value"), "{err}");
    }

    #[test]
    fn unknown_long_option_is_an_error() {
        let err = parse_search_args(&["cat", "--unknown"]).unwrap_err();
        assert!(err.contains("unknown option"), "{err}");
    }

    #[test]
    fn missing_query_is_an_error() {
        let err = parse_search_args(&["--sort", "score"]).unwrap_err();
        assert!(err.contains("missing tags"), "{err}");
    }
}
