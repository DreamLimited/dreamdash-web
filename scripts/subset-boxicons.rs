// Run from the site root. No changes to the published file until both tools succeed.
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Error};
use std::process::Command;
use std::{fs, path::Path};

#[cfg(test)]
mod boxicons_tests;

fn icon(s: &str) -> bool {
    s.strip_prefix("bx")
        .and_then(|s| s.split_once('-'))
        .is_some_and(|(prefix, name)| {
            prefix.bytes().all(|b| b.is_ascii_lowercase()) && !name.is_empty()
        })
}

fn points(css: &str, html: &str, js: &str) -> Result<String, String> {
    let mut table = BTreeMap::new();
    for rule in css.split('}') {
        let Some((selectors, value)) = rule.split_once("{content:\"\\") else {
            continue;
        };
        let Some(code) = value
            .strip_suffix('"')
            .and_then(|s| u32::from_str_radix(s, 16).ok())
        else {
            continue;
        };
        for selector in selectors.split(',') {
            let name = selector
                .trim()
                .trim_start_matches('.')
                .trim_end_matches(":before");
            if icon(name) {
                table.insert(name, code);
            }
        }
    }

    let mut used = BTreeSet::new();
    for tail in html.split("class").skip(1) {
        let Some(value) = tail.trim_start().strip_prefix('=').map(str::trim_start) else {
            continue;
        };
        if let Some(quote @ ('\'' | '"')) = value.chars().next()
            && let Some((classes, _)) = value[1..].split_once(quote)
        {
            used.extend(classes.split_whitespace().filter(|name| icon(name)));
        }
    }
    used.extend(
        js.split(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_')
            .filter(|name| icon(name)),
    );
    let mut codes = BTreeSet::new();
    let mut unknown = Vec::new();
    for name in used {
        match table.get(name) {
            Some(&code) => {
                codes.insert(code);
            }
            None if matches!(
                name,
                "bx-rotate-90"
                    | "bx-rotate-180"
                    | "bx-rotate-270"
                    | "bx-flip-horizontal"
                    | "bx-flip-vertical"
            ) => {}
            None => unknown.push(name),
        }
    }
    if !unknown.is_empty() {
        return Err(format!("unresolved icon classes: {}", unknown.join(", ")));
    }
    if codes.is_empty() {
        return Err("no icon classes found".into());
    }
    Ok(codes
        .into_iter()
        .map(|n| format!("{n:x}"))
        .collect::<Vec<_>>()
        .join(","))
}

fn run(command: &mut Command) -> io::Result<()> {
    let status = command.status()?;
    if !status.success() {
        return Err(Error::other(format!("{command:?} exited with {status}")));
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let mut html = String::new();
    for entry in fs::read_dir(".")? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "html") {
            html.push_str(&fs::read_to_string(path)?);
            html.push('\n');
        }
    }
    let css = fs::read_to_string("assets/css/boxicons.min.css")?;
    let js = fs::read_to_string("assets/js/main.js")?;
    let codes = points(&css, &html, &js).map_err(Error::other)?;
    let fonts = Path::new("assets/fonts");
    let work = fonts.join(format!(".subset-{}", std::process::id()));
    fs::create_dir(&work)?;
    let result = (|| {
        let ttf = work.join("icons.ttf");
        let woff = work.join("icons.woff2");
        run(Command::new("hb-subset")
            .arg(fonts.join("boxicons.ttf"))
            .arg(format!("--unicodes={codes}"))
            .args([
                "--no-hinting",
                "--notdef-outline",
                "--layout-features=*",
                "--output-file",
            ])
            .arg(&ttf))?;
        run(Command::new("woff2_compress").arg(&ttf))?;
        let size = fs::metadata(&woff)?.len();
        if size == 0 {
            return Err(Error::other("empty font"));
        }
        fs::rename(woff, fonts.join("boxicons.woff2"))?;
        println!("boxicons: {} icons, {size} bytes", codes.split(',').count());
        Ok(())
    })();
    let cleanup = fs::remove_dir_all(work);
    result.and(cleanup)
}
