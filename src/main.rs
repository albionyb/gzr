//! gzr CLI demo: exercises the ported Gz core-logic modules.
//! This is an experiment harness, not a browser. There is no
//! WebView, no Android UI and no network here; see README.md.
//! Subcommands and output mirror the gzb (Blood) CLI.

use std::process::ExitCode;

use gzr::adblock::{ad_is_allowed, ad_is_blocked, ad_parse_blocklist};
use gzr::bmicons::{bm_icons, bm_tool_icons, BM_SCREENSHOT_RES};
use gzr::downloads::dl_clean_name;
use gzr::fx::{
    alive_count, chest_open_t, coin_fountain, count_up, drought_tier, spark_burst,
    spark_tier, step_particles,
};
use gzr::l10n::l10n_tr;
use gzr::search::{address_resolve, search_engines, search_url, SEARCH_DEFAULT_ID};
use gzr::theme::{theme_preset_at, theme_presets, theme_resolve, theme_slots, theme_swatches};
use gzr::urlgate::url_sanitize;

const GZR_HELP: &str = "gzr - Gz core logic ported to Rust (experiment)\n\
\n\
usage:\n\
  gzr check <url> [games-dir]     UrlGate: print loadable URL or BLOCKED\n\
  gzr address <text...>           address-bar decision (search vs URL)\n\
  gzr search <engine> <query...>  build a search URL\n\
  gzr engines                     list the 16 search engines\n\
  gzr adblock <host> [page-host]  adblock check against a demo list\n\
  gzr clean <file name...>        download file-name sanitization\n\
  gzr tr <lang> <text...>         L10n lookup (en/zh/ja, English fallback)\n\
  gzr theme [preset-index]        theme presets, slots and swatches\n\
  gzr icons                       bookmark picker and tool icons\n\
  gzr fx                          Spark/Drop FX formula sample\n\
  gzr demo                        run one of each";

fn join_from(args: &[String], from: usize) -> String {
    args[from..].join(" ")
}

fn cmd_check(args: &[String]) -> u8 {
    if args.len() < 2 {
        println!("usage: gzr check <url> [games-dir]");
        return 2;
    }
    let games = if args.len() > 2 { &args[2] } else { "/data/games" };
    match url_sanitize(&args[1], games) {
        Some(v) => {
            println!("{v}");
            0
        }
        None => {
            println!("BLOCKED");
            1
        }
    }
}

fn cmd_address(args: &[String]) -> u8 {
    if args.len() < 2 {
        println!("usage: gzr address <text...>");
        return 2;
    }
    match address_resolve(&join_from(args, 1), SEARCH_DEFAULT_ID) {
        Some(v) => {
            println!("{v}");
            0
        }
        None => {
            println!("BLOCKED");
            1
        }
    }
}

fn cmd_search(args: &[String]) -> u8 {
    if args.len() < 3 {
        println!("usage: gzr search <engine> <query...>");
        return 2;
    }
    println!("{}", search_url(&args[1], &join_from(args, 2)));
    0
}

fn cmd_engines() -> u8 {
    for e in search_engines() {
        println!("{}\t{}\t{}", e.id, e.name, e.group);
    }
    0
}

fn cmd_adblock(args: &[String]) -> u8 {
    if args.len() < 2 {
        println!("usage: gzr adblock <host> [page-host]");
        return 2;
    }
    let page = if args.len() > 2 { &args[2] } else { "" };
    // Demo list only; Gz loads assets/blocklist_*.txt at runtime.
    let domains =
        ad_parse_blocklist("doubleclick.net\ngooglesyndication.com\n0.0.0.0 ads.example.net\n");
    if ad_is_allowed(&args[1]) {
        println!("ALLOWED (game host)");
        return 0;
    }
    if ad_is_blocked(&args[1], page, &domains) {
        println!("BLOCKED");
        return 1;
    }
    println!("allowed");
    0
}

fn cmd_clean(args: &[String]) -> u8 {
    if args.len() < 2 {
        println!("usage: gzr clean <file name...>");
        return 2;
    }
    println!("{}", dl_clean_name(&join_from(args, 1)));
    0
}

fn cmd_tr(args: &[String]) -> u8 {
    if args.len() < 3 {
        println!("usage: gzr tr <lang> <text...>");
        return 2;
    }
    println!("{}", l10n_tr(&args[1], &join_from(args, 2)));
    0
}

fn hex6(color: i64) -> String {
    format!("#{:06X}", color % 0x1000000)
}

fn cmd_theme(args: &[String]) -> u8 {
    for (i, p) in theme_presets().iter().enumerate() {
        println!("{}\t{}\tbg {}\taccent {}", i, p.name, hex6(p.bg), hex6(p.accent));
    }
    println!(
        "slots {}, swatches {}",
        theme_slots().len(),
        theme_swatches().len()
    );
    if args.len() > 1 && args[1].len() == 1 {
        let p = theme_preset_at(args[1].as_bytes()[0] as i64 - 48);
        println!(
            "preset {}: text {}, surface {}",
            p.name,
            hex6(p.text),
            hex6(p.surface)
        );
    }
    0
}

fn cmd_icons() -> u8 {
    for icon in bm_icons() {
        println!("{}\t{}\t{}", icon.key, icon.name, icon.res);
    }
    println!(
        "tool icons {}, screenshot {}",
        bm_tool_icons().len(),
        BM_SCREENSHOT_RES
    );
    0
}

fn cmd_fx() -> u8 {
    let mut ps = spark_burst(42, 60, 160.0, 200.0);
    let mut coins = coin_fountain(7, 40, 160.0, 200.0);
    for _ in 0..60 {
        step_particles(&mut ps, 0.0167, 420.0, 0.985);
        step_particles(&mut coins, 0.0167, 620.0, 0.995);
    }
    println!(
        "spark alive {}/60, coins alive {}/40 after 1s",
        alive_count(&ps),
        alive_count(&coins)
    );
    println!(
        "chest_open_t(0.5)={} count_up(0,300,0.5)={}",
        chest_open_t(0.5),
        count_up(0.0, 300.0, 0.5)
    );
    println!(
        "spark_tier(240,300)={} drought_tier(80)={}",
        spark_tier(240, 300),
        drought_tier(80)
    );
    0
}

fn cmd_demo() -> u8 {
    let cases = [
        "https://game.granbluefantasy.jp/",
        "http://example.com/x",
        "gbf.wiki/",
        "javascript:alert(1)",
        "file:///data/games/game.html",
        "file:///sdcard/evil.html",
    ];
    for c in cases {
        let verdict = url_sanitize(c, "/data/games").unwrap_or_else(|| "BLOCKED".to_string());
        println!("check {c} -> {verdict}");
    }
    println!(
        "search baidu 'granblue raid' -> {}",
        search_url("baidu", "granblue raid")
    );
    let domains = ad_parse_blocklist("doubleclick.net\n");
    println!(
        "adblock x.doubleclick.net -> {}",
        if ad_is_blocked("x.doubleclick.net", "example.com", &domains) {
            "BLOCKED"
        } else {
            "allowed"
        }
    );
    println!(
        "adblock game.granbluefantasy.jp -> {}",
        if ad_is_allowed("game.granbluefantasy.jp") {
            "ALLOWED (game host)"
        } else {
            "?"
        }
    );
    println!("clean '../../evil?.txt' -> {}", dl_clean_name("../../evil?.txt"));
    println!(
        "tr zh 'Settings' -> {}, ja -> {}",
        l10n_tr("zh", "Settings"),
        l10n_tr("ja", "Settings")
    );
    println!(
        "theme 0 {} accent {}, icons {} picker + {} tool",
        theme_preset_at(0).name,
        hex6(theme_resolve(0, "accent", 0)),
        bm_icons().len(),
        bm_tool_icons().len()
    );
    cmd_fx()
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        println!("{GZR_HELP}");
        return ExitCode::from(0);
    }
    let code = match args[0].as_str() {
        "check" => cmd_check(&args),
        "address" => cmd_address(&args),
        "search" => cmd_search(&args),
        "engines" => cmd_engines(),
        "adblock" => cmd_adblock(&args),
        "clean" => cmd_clean(&args),
        "tr" => cmd_tr(&args),
        "theme" => cmd_theme(&args),
        "icons" => cmd_icons(),
        "fx" => cmd_fx(),
        "demo" => cmd_demo(),
        "help" => {
            println!("{GZR_HELP}");
            0
        }
        _ => {
            println!("{GZR_HELP}");
            2
        }
    };
    ExitCode::from(code)
}
