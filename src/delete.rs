use std::io::{BufRead, IsTerminal, Write};

use anyhow::{Context, Result, bail};
use regex::Regex;

use crate::client;
use crate::config::Config;
use crate::models::History;
use crate::search::normalize_pwd;

/// Options for `clh delete`.
pub struct DeleteOptions<'a> {
    /// Regular expression matched against each record's command.
    pub pattern: &'a str,
    /// Only records recorded in exactly this directory.
    pub pwd: Option<&'a str>,
    /// Only records from this host (overrides `search.hostname` in the config).
    pub hostname: Option<&'a str>,
    /// List the matching records without deleting them.
    pub dry_run: bool,
    /// Delete without asking for confirmation.
    pub yes: bool,
}

/// Delete every record whose command matches `opts.pattern`.
///
/// The matching records are listed on stdout first. Unless `--yes` or `--dry-run`
/// is given, the user is asked to confirm on the terminal.
pub fn run_delete(cfg: &Config, opts: &DeleteOptions) -> Result<()> {
    run_delete_with(cfg, opts, &mut std::io::stdout(), confirm_on_terminal)
}

fn run_delete_with<W, C>(cfg: &Config, opts: &DeleteOptions, out: &mut W, confirm: C) -> Result<()>
where
    W: Write,
    C: FnOnce(usize) -> Result<bool>,
{
    let re =
        Regex::new(opts.pattern).with_context(|| format!("invalid pattern {:?}", opts.pattern))?;

    let mut cfg = cfg.clone();
    if let Some(hostname) = opts.hostname {
        cfg.search.hostname = Some(hostname.to_string());
    }
    let pwds: Vec<String> = opts.pwd.map(normalize_pwd).into_iter().collect();

    // Fetch everything before deleting: deleting while paginating would shift the
    // offsets and skip records.
    let records = client::fetch_all(&cfg, &pwds)?;
    let targets = matching_records(&records, &re);

    for r in &targets {
        writeln!(
            out,
            "{}\t{}\t{}\t{}",
            r.id,
            r.hostname,
            r.working_directory.as_deref().unwrap_or("-"),
            r.command
        )?;
    }

    if targets.is_empty() {
        eprintln!("clh: no records matched");
        return Ok(());
    }
    if opts.dry_run {
        eprintln!(
            "clh: {} record(s) would be deleted (dry run)",
            targets.len()
        );
        return Ok(());
    }
    if !opts.yes && !confirm(targets.len())? {
        eprintln!("clh: aborted; nothing deleted");
        return Ok(());
    }

    for r in &targets {
        client::delete_history(&cfg, r.id).with_context(|| format!("deleting record {}", r.id))?;
    }
    eprintln!("clh: deleted {} record(s)", targets.len());
    Ok(())
}

/// Records whose command matches `re`, in server order.
fn matching_records<'a>(records: &'a [History], re: &Regex) -> Vec<&'a History> {
    records.iter().filter(|r| re.is_match(&r.command)).collect()
}

/// Ask "Delete N record(s)? [y/N]" on the terminal.
///
/// Refuses to guess when stdin is not a terminal, so a pipe can't silently answer.
fn confirm_on_terminal(count: usize) -> Result<bool> {
    let stdin = std::io::stdin();
    if !stdin.is_terminal() {
        bail!("stdin is not a terminal; pass --yes to delete without confirmation");
    }
    eprint!("Delete {count} record(s)? [y/N] ");
    std::io::stderr().flush()?;
    let mut answer = String::new();
    stdin.lock().read_line(&mut answer)?;
    Ok(matches!(answer.trim(), "y" | "Y" | "yes" | "YES"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{AddConfig, SearchConfig, ServerConfig};
    use mockito::{Matcher, Server};

    fn make_config(url: &str) -> Config {
        Config {
            server: ServerConfig {
                url: url.to_string(),
                basic_auth_user: None,
                basic_auth_password: None,
            },
            search: SearchConfig::default(),
            add: AddConfig::default(),
        }
    }

    fn opts(pattern: &str) -> DeleteOptions<'_> {
        DeleteOptions {
            pattern,
            pwd: None,
            hostname: None,
            dry_run: false,
            yes: false,
        }
    }

    fn history_json(id: i32, command: &str) -> serde_json::Value {
        serde_json::json!({
            "id": id,
            "hostname": "host",
            "working_directory": "/tmp",
            "command": command,
            "created_at": "2024-01-01T00:00:00Z",
            "updated_at": "2024-01-01T00:00:00Z"
        })
    }

    fn mock_list(
        server: &mut Server,
        query: Matcher,
        records: &[serde_json::Value],
    ) -> mockito::Mock {
        server
            .mock("GET", "/")
            .match_query(query)
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(serde_json::to_string(records).unwrap())
            .create()
    }

    fn sample_records() -> Vec<serde_json::Value> {
        vec![
            history_json(1, "git push --force"),
            history_json(2, "git status"),
            history_json(3, "git push --force origin main"),
        ]
    }

    #[test]
    fn deletes_only_matching_records_after_confirmation() {
        let mut server = Server::new();
        let _list = mock_list(&mut server, Matcher::Any, &sample_records());
        let del1 = server.mock("DELETE", "/1").with_status(204).create();
        let del3 = server.mock("DELETE", "/3").with_status(204).create();
        let del2 = server.mock("DELETE", "/2").expect(0).create();

        let mut out = Vec::new();
        let mut asked = None;
        run_delete_with(
            &make_config(&server.url()),
            &opts("^git push"),
            &mut out,
            |n| {
                asked = Some(n);
                Ok(true)
            },
        )
        .unwrap();

        del1.assert();
        del3.assert();
        del2.assert();
        drop(server);
        assert_eq!(asked, Some(2));
        let out = String::from_utf8(out).unwrap();
        assert!(out.contains("1\thost\t/tmp\tgit push --force\n"), "{out}");
        assert!(!out.contains("git status"), "{out}");
    }

    #[test]
    fn declining_confirmation_deletes_nothing() {
        let mut server = Server::new();
        let _list = mock_list(&mut server, Matcher::Any, &sample_records());
        let del = server.mock("DELETE", Matcher::Any).expect(0).create();

        run_delete_with(
            &make_config(&server.url()),
            &opts("^git push"),
            &mut Vec::new(),
            |_| Ok(false),
        )
        .unwrap();

        del.assert();
        drop(server);
    }

    #[test]
    fn dry_run_lists_but_never_deletes_or_asks() {
        let mut server = Server::new();
        let _list = mock_list(&mut server, Matcher::Any, &sample_records());
        let del = server.mock("DELETE", Matcher::Any).expect(0).create();

        let mut out = Vec::new();
        let o = DeleteOptions {
            dry_run: true,
            ..opts("^git push")
        };
        run_delete_with(&make_config(&server.url()), &o, &mut out, |_| {
            panic!("dry run must not ask for confirmation")
        })
        .unwrap();

        del.assert();
        drop(server);
        assert_eq!(String::from_utf8(out).unwrap().lines().count(), 2);
    }

    #[test]
    fn yes_skips_confirmation() {
        let mut server = Server::new();
        let _list = mock_list(&mut server, Matcher::Any, &sample_records());
        let del = server.mock("DELETE", "/2").with_status(204).create();

        let o = DeleteOptions {
            yes: true,
            ..opts("^git status$")
        };
        run_delete_with(&make_config(&server.url()), &o, &mut Vec::new(), |_| {
            panic!("--yes must not ask for confirmation")
        })
        .unwrap();

        del.assert();
        drop(server);
    }

    #[test]
    fn sends_pwd_and_hostname_filters() {
        let mut server = Server::new();
        let list = mock_list(
            &mut server,
            Matcher::AllOf(vec![
                Matcher::UrlEncoded("pwd".into(), "/repo/app".into()),
                Matcher::UrlEncoded("hostname".into(), "box".into()),
            ]),
            &[],
        );

        let o = DeleteOptions {
            pwd: Some("/repo/app/"),
            hostname: Some("box"),
            ..opts(".")
        };
        run_delete_with(&make_config(&server.url()), &o, &mut Vec::new(), |_| {
            panic!("nothing matched, so nothing to confirm")
        })
        .unwrap();

        list.assert();
        drop(server);
    }

    #[test]
    fn invalid_pattern_is_an_error_before_any_request() {
        let mut server = Server::new();
        let list = server.mock("GET", Matcher::Any).expect(0).create();

        let err = run_delete_with(
            &make_config(&server.url()),
            &opts("[oops"),
            &mut Vec::new(),
            |_| Ok(true),
        )
        .unwrap_err();

        list.assert();
        drop(server);
        assert!(err.to_string().contains("invalid pattern"), "{err}");
    }
}
