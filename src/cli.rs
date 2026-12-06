//! 起動オプション (`--help` / `--version` / `--license`)。
//!
//! ビルド済みのバイナリを配ったときも、受け取った人がライセンス (このシェル自身と、
//! 取り込んでいる依存クレートの分) を確認できるよう、全文を実行ファイルに埋め込む。
//! 依存クレートの分 (THIRD-PARTY-LICENSES.txt) は cargo-about で生成する (about.toml 参照)。

use std::io::Write;

const NAME: &str = env!("CARGO_PKG_NAME");
const VERSION: &str = env!("CARGO_PKG_VERSION");
const LICENSE: &str = env!("CARGO_PKG_LICENSE");

const LICENSE_MIT: &str = include_str!("../LICENSE-MIT");
const LICENSE_APACHE: &str = include_str!("../LICENSE-APACHE");
const THIRD_PARTY_LICENSES: &str = include_str!("../THIRD-PARTY-LICENSES.txt");

/// 起動オプションを処理する。表示して終了するオプションなら、その終了ステータスを返す。
/// シェルを起動するなら `None`。
pub fn handle_args() -> Option<i32> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (code, text) = respond(&args)?;
    let mut out = std::io::stdout().lock();
    if code == 0 {
        // `| head` などで途中で閉じられても panic しないよう、書き込みエラーは無視する。
        let _ = out.write_all(text.as_bytes());
    } else {
        let _ = std::io::stderr().write_all(text.as_bytes());
    }
    Some(code)
}

/// 引数に対する (終了ステータス, 出力) を返す。シェルを起動するなら `None`。
///
/// ターミナルやログイン処理がシェルを起動するときに付けることのある `-l` / `--login` /
/// `-i` は、互換のため受け付けて無視する (エラーにするとシェル自体が起動できなくなる)。
fn respond(args: &[String]) -> Option<(i32, String)> {
    let mut rest = args
        .iter()
        .filter(|a| !matches!(a.as_str(), "-l" | "--login" | "-i"));
    let first = rest.next()?;
    let text = match first.as_str() {
        "-h" | "--help" => help(),
        "-V" | "--version" => version(),
        "--license" => license(),
        other => return Some((2, usage_error(&format!("unknown option '{}'", other)))),
    };
    if let Some(extra) = rest.next() {
        return Some((2, usage_error(&format!("unexpected argument '{}'", extra))));
    }
    Some((0, text))
}

fn usage_error(msg: &str) -> String {
    format!(
        "{}: {}\nTry '{} --help' for more information.\n",
        NAME, msg, NAME
    )
}

fn version() -> String {
    format!(
        "{} {}\nLicense: {} (run with --license for the full texts)\n",
        NAME, VERSION, LICENSE
    )
}

fn help() -> String {
    format!(
        "\
{NAME} {VERSION}
An interactive shell. Commands are run with bash syntax.

Usage: {NAME} [OPTION]

Options:
  -h, --help      Show this help and exit
  -V, --version   Show the version and license and exit
      --license   Show the full license texts, including the third-party
                  crates built into this program, and exit
  -l, --login, -i Accepted for compatibility; no effect

Files:
  ~/.my_shell_rc        Commands run at startup
  ~/.my_shell_history   Command history
  ~/.my_shell_paths     Paths recorded for the Ctrl+G picker

See MANUAL.md in the repository for details.
"
    )
}

fn license() -> String {
    format!(
        "\
{NAME} {VERSION} is licensed under either of

  * MIT License
  * Apache License, Version 2.0

at your option. Both license texts follow, and after them the licenses of the
third-party crates built into this program.

================================================================================
MIT License (LICENSE-MIT)
================================================================================

{LICENSE_MIT}
================================================================================
Apache License, Version 2.0 (LICENSE-APACHE)
================================================================================

{LICENSE_APACHE}

{THIRD_PARTY_LICENSES}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn no_args_or_login_flags_start_the_shell() {
        assert!(respond(&args(&[])).is_none());
        assert!(respond(&args(&["-l"])).is_none());
        assert!(respond(&args(&["--login", "-i"])).is_none());
    }

    #[test]
    fn info_options_print_and_exit() {
        let (code, out) = respond(&args(&["--version"])).unwrap();
        assert_eq!(code, 0);
        assert!(out.starts_with(&format!("{NAME} {VERSION}\n")));
        assert!(out.contains("MIT OR Apache-2.0"));
        assert_eq!(respond(&args(&["-V"])).unwrap().1, out);

        let (code, out) = respond(&args(&["-h"])).unwrap();
        assert_eq!(code, 0);
        assert!(out.contains("--license"));

        // ログイン用の引数と一緒でも表示できる
        assert_eq!(respond(&args(&["-l", "--help"])).unwrap().0, 0);
    }

    #[test]
    fn license_includes_own_and_third_party_texts() {
        let (code, out) = respond(&args(&["--license"])).unwrap();
        assert_eq!(code, 0);
        assert!(out.contains("Copyright (c) 2026 Shogo Yoshizawa"));
        assert!(out.contains("Apache License\n                           Version 2.0"));
        assert!(out.contains("THIRD-PARTY LICENSES"));
        assert!(out.contains("  - crossterm "));
        // このシェル自身は第三者の依存として載せない (about.toml の private.ignore)
        let third_party = &out[out.find("THIRD-PARTY LICENSES").unwrap()..];
        assert!(!third_party.contains(&format!("  - {NAME} ")));
    }

    #[test]
    fn unknown_or_extra_arguments_are_errors() {
        let (code, out) = respond(&args(&["--bogus"])).unwrap();
        assert_eq!(code, 2);
        assert!(out.contains("unknown option '--bogus'"));
        let (code, out) = respond(&args(&["--help", "x"])).unwrap();
        assert_eq!(code, 2);
        assert!(out.contains("unexpected argument 'x'"));
        // `-c 'cmd'` のようなコマンド実行は未対応なのでエラー (黙って対話シェルを開かない)
        let (code, out) = respond(&args(&["-c", "ls"])).unwrap();
        assert_eq!(code, 2);
        assert!(out.contains("unknown option '-c'"));
    }
}
