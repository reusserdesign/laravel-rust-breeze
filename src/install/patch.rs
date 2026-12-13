//! Edits to the application's own files. They work on the text of a new application's files and
//! leave a file alone when it already has the change, so running the installer twice is safe.

use std::io;

use super::{CRATE_NAME, Stack, unpatchable};

/// Adds `pub mod` declarations for `modules` to a `mod.rs`, keeping its block of declarations
/// sorted.
pub(super) fn add_modules(src: &str, modules: &[&str]) -> String {
    let declared = |module: &str| {
        src.lines().any(|line| {
            let line = line.trim();
            line == format!("pub mod {module};") || line == format!("mod {module};")
        })
    };
    let missing: Vec<&&str> = modules.iter().filter(|module| !declared(module)).collect();
    if missing.is_empty() {
        return src.to_owned();
    }

    let mut lines: Vec<String> = src.lines().map(str::to_owned).collect();
    let is_declaration = |line: &str| line.starts_with("pub mod ") || line.starts_with("mod ");
    let start = lines.iter().position(|line| is_declaration(line));
    let (start, end) = match start {
        Some(start) => {
            let end = lines[start..]
                .iter()
                .position(|line| !is_declaration(line))
                .map_or(lines.len(), |offset| start + offset);
            (start, end)
        }
        None => (0, 0),
    };

    let mut block: Vec<String> = lines.drain(start..end).collect();
    block.extend(missing.iter().map(|module| format!("pub mod {module};")));
    block.sort_by(|a, b| module_name(a).cmp(module_name(b)));
    if start == 0 && end == 0 && !lines.is_empty() {
        block.push(String::new());
    }
    lines.splice(start..start, block);

    let mut out = lines.join("\n");
    out.push('\n');
    out
}

fn module_name(line: &str) -> &str {
    line.trim_start_matches("pub ")
        .trim_start_matches("mod ")
        .trim_end_matches(';')
}

/// Makes the `User` model implement `MustVerifyEmail` and become a mail recipient, which
/// verification and password reset emails need.
pub(super) fn user_model(src: &str) -> io::Result<String> {
    if !src.contains("pub struct User") {
        return Err(unpatchable("it has no `pub struct User`"));
    }
    let mut out = src.to_owned();

    if !out.contains("MustVerifyEmail") {
        let Some(derive) = out
            .lines()
            .find(|line| line.trim_start().starts_with("#[derive(") && line.contains("Authenticatable"))
            .map(str::to_owned)
        else {
            return Err(unpatchable(
                "add `MustVerifyEmail` to the User model's derives yourself",
            ));
        };
        let updated = derive.replacen(")]", ", MustVerifyEmail)]", 1);
        out = out.replacen(&derive, &updated, 1);
        out = add_import(&out, "laravel::auth", "MustVerifyEmail");
    }

    if !out.contains("for Address") {
        out = add_import(&out, "laravel::mail", "Address");
        let at = item_end(&out, "pub struct User");
        out.insert_str(
            at,
            "\n\nimpl From<&User> for Address {\n    fn from(user: &User) -> Self {\n        \
             Address::new(&user.email).with_name(&user.name)\n    }\n}",
        );
    }

    Ok(out)
}

/// Registers the Breeze provider in `src/app.rs`.
pub(super) fn register_provider(src: &str) -> io::Result<String> {
    if src.contains("laravel_breeze::Breeze") {
        return Ok(src.to_owned());
    }
    let line = "providers.add(laravel_breeze::Breeze);";

    if let Some(at) = src.find(".with_providers(|providers| {") {
        let end = at + src[at..].find('\n').unwrap_or(src.len() - at);
        let indent = indentation(src, at);
        let mut out = src.to_owned();
        out.insert_str(end, &format!("\n{indent}    {line}"));
        return Ok(out);
    }

    let Some(at) = src.find("Application::configure()") else {
        return Err(unpatchable(
            "register the provider yourself: `.with_providers(|providers| { providers.add(laravel_breeze::Breeze); })`",
        ));
    };
    let end = at + src[at..].find('\n').unwrap_or(src.len() - at);
    let indent = src[end + 1..]
        .lines()
        .next()
        .map(|next| &next[..next.len() - next.trim_start().len()])
        .filter(|indent| !indent.is_empty())
        .map_or_else(|| format!("{}    ", indentation(src, at)), str::to_owned);

    let mut out = src.to_owned();
    out.insert_str(
        end,
        &format!("\n{indent}.with_providers(|providers| {{\n{indent}    {line}\n{indent}}})"),
    );
    Ok(out)
}

/// Shares the logged-in user with every Inertia page as `auth.user`.
pub(super) fn share_user(src: &str) -> io::Result<String> {
    if src.contains("auth =>") {
        return Ok(src.to_owned());
    }
    let Some(at) = src.find("props! {") else {
        return Err(unpatchable(
            "share `auth => json!({ \"user\": request.user::<User>().await? })` with your pages yourself",
        ));
    };
    let end = at + src[at..].find('\n').unwrap_or(src.len() - at);
    let indent = src[end + 1..]
        .lines()
        .next()
        .map(|next| &next[..next.len() - next.trim_start().len()])
        .unwrap_or("            ")
        .to_owned();

    let mut out = src.to_owned();
    out.insert_str(
        end,
        &format!("\n{indent}auth => json!({{ \"user\": request.user::<User>().await? }}),"),
    );
    out = add_use(&out, "use serde_json::json;");
    out = add_use(&out, "use crate::models::User;");

    Ok(out)
}

/// Adds this crate to `[dependencies]`, with the `minijinja` feature for the html stack.
pub(super) fn add_dependency(src: &str, requirement: &str, minijinja: bool) -> String {
    let existing = src
        .lines()
        .find(|line| line.split('=').next().is_some_and(|key| key.trim() == CRATE_NAME));

    let Some(existing) = existing else {
        let line = if minijinja {
            format!("{CRATE_NAME} = {{ version = \"{requirement}\", features = [\"minijinja\"] }}")
        } else {
            format!("{CRATE_NAME} = \"{requirement}\"")
        };
        return match src.find("[dependencies]\n") {
            Some(at) => {
                let mut out = src.to_owned();
                out.insert_str(at + "[dependencies]\n".len(), &format!("{line}\n"));
                sort_dependencies(&out)
            }
            None => format!("{}\n[dependencies]\n{line}\n", src.trim_end()),
        };
    };

    if !minijinja || existing.contains("minijinja") {
        return src.to_owned();
    }

    let (key, value) = existing.split_once('=').unwrap_or((existing, ""));
    let value = value.trim();
    let updated = if let Some(version) = value.strip_prefix('"') {
        format!("{key}= {{ version = \"{}, features = [\"minijinja\"] }}", version)
    } else if let Some(at) = value.find("features = [") {
        let at = at + "features = [".len();
        format!("{key}= {}\"minijinja\", {}", &value[..at], &value[at..])
    } else if let Some(table) = value.strip_suffix('}') {
        format!("{key}= {}, features = [\"minijinja\"] }}", table.trim_end())
    } else {
        return src.to_owned();
    };

    src.replacen(existing, &updated, 1)
}

/// Sorts the lines of the `[dependencies]` table that are single-line dependencies, as `cargo add`
/// keeps them, when they were sorted before.
fn sort_dependencies(src: &str) -> String {
    let Some(start) = src.find("[dependencies]\n").map(|at| at + "[dependencies]\n".len()) else {
        return src.to_owned();
    };
    let end = src[start..]
        .find("\n\n")
        .or_else(|| src[start..].find("\n["))
        .map_or(src.len(), |at| start + at + 1);
    let mut lines: Vec<&str> = src[start..end].lines().collect();
    if lines
        .iter()
        .any(|line| line.trim().is_empty() || line.starts_with('#') || !line.contains('='))
    {
        return src.to_owned();
    }
    let without_ours: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|line| !line.starts_with(CRATE_NAME))
        .collect();
    if !without_ours.is_sorted() {
        return src.to_owned();
    }
    lines.sort_unstable();

    format!("{}{}\n{}", &src[..start], lines.join("\n"), &src[end..])
}

/// Updates `vite.config.ts` for a stack.
pub(super) fn vite_config(src: &str, stack: Stack) -> io::Result<String> {
    let mut out = src.to_owned();
    match stack {
        Stack::Vue => {
            out = out.replacen(
                "import react from '@vitejs/plugin-react';",
                "import vue from '@vitejs/plugin-vue';",
                1,
            );
            out = out.replacen(
                "react(),",
                "vue({\n            template: {\n                transformAssetUrls: {\n                    \
                 base: null,\n                    includeAbsolute: false,\n                },\n            },\n        }),",
                1,
            );
            out = out.replace("'resources/js/app.tsx'", "'resources/js/app.ts'");
        }
        Stack::Html => {
            if out.contains("resources/js/breeze.ts") {
                return Ok(out);
            }
            let Some(at) = out.find("input:") else {
                return Err(unpatchable(
                    "add 'resources/css/app.css' and 'resources/js/breeze.ts' to the laravel plugin's input yourself",
                ));
            };
            let value_start = at + "input:".len();
            let rest = &out[value_start..];
            let trimmed = rest.trim_start();
            let value_start = value_start + (rest.len() - trimmed.len());
            let (items, value_end) = if trimmed.starts_with('[') {
                let close = trimmed
                    .find(']')
                    .ok_or_else(|| unpatchable("the laravel plugin's input isn't closed"))?;
                (
                    trimmed[1..close].trim().trim_end_matches(',').to_owned(),
                    value_start + close + 1,
                )
            } else {
                let quote = trimmed.chars().next().unwrap_or('\'');
                let close = trimmed[1..]
                    .find(quote)
                    .ok_or_else(|| unpatchable("the laravel plugin's input isn't a string or a list"))?;
                (trimmed[..close + 2].to_owned(), value_start + close + 2)
            };
            let mut list = vec![items];
            if !out.contains("resources/css/app.css") {
                list.push("'resources/css/app.css'".to_owned());
            }
            list.push("'resources/js/breeze.ts'".to_owned());
            out.replace_range(value_start..value_end, &format!("[{}]", list.join(", ")));
        }
        Stack::React | Stack::Api => {}
    }

    Ok(out)
}

/// Adds `name` to the `use {path}::...;` declaration, or a new one.
fn add_import(src: &str, path: &str, name: &str) -> String {
    let braced = format!("use {path}::{{");
    if let Some(at) = src.find(&braced) {
        let close = at + src[at..].find('}').unwrap_or(0);
        let names: Vec<&str> = src[at + braced.len()..close].split(',').map(str::trim).collect();
        let mut names: Vec<&str> = names.into_iter().filter(|name| !name.is_empty()).collect();
        names.push(name);
        names.sort_unstable();
        return format!("{}{}{}", &src[..at + braced.len()], names.join(", "), &src[close..]);
    }

    let single = format!("use {path}::");
    if let Some(at) = src.find(&single) {
        let end = at + src[at..].find(';').unwrap_or(0);
        let existing = &src[at + single.len()..end];
        if !existing.contains("::") {
            let mut names = [existing, name];
            names.sort_unstable();
            return format!("{}{{{}}}{}", &src[..at + single.len()], names.join(", "), &src[end..]);
        }
    }

    add_use(src, &format!("use {path}::{name};"))
}

/// Adds a `use` declaration after the file's last one, keeping its group sorted.
fn add_use(src: &str, declaration: &str) -> String {
    if src.contains(declaration) {
        return src.to_owned();
    }
    let crate_local = declaration.starts_with("use crate::");
    let mut lines: Vec<&str> = src.lines().collect();
    let group: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.starts_with("use ") && line.starts_with("use crate::") == crate_local)
        .map(|(index, _)| index)
        .collect();

    let at = if let Some(&last) = group.last() {
        group
            .iter()
            .copied()
            .find(|&index| lines[index] > declaration)
            .unwrap_or(last + 1)
    } else if let Some(last) = lines.iter().rposition(|line| line.starts_with("use ")) {
        lines.insert(last + 1, "");
        last + 2
    } else {
        lines.insert(0, "");
        0
    };
    lines.insert(at, declaration);

    let mut out = lines.join("\n");
    out.push('\n');
    out
}

/// The byte offset just after the item that starts with `start`, by matching its braces.
fn item_end(src: &str, start: &str) -> usize {
    let Some(at) = src.find(start) else {
        return src.trim_end().len();
    };
    let mut depth = 0;
    for (offset, c) in src[at..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return at + offset + 1;
                }
            }
            _ => {}
        }
    }

    src.trim_end().len()
}

/// The indentation of the line that contains byte `at`.
fn indentation(src: &str, at: usize) -> String {
    let line_start = src[..at].rfind('\n').map_or(0, |index| index + 1);
    let line = &src[line_start..];

    line[..line.len() - line.trim_start().len()].to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modules_are_added_in_order_once() {
        let src = "pub mod api;\npub mod channels;\npub mod web;\n";
        let out = add_modules(src, &["auth"]);
        assert_eq!(out, "pub mod api;\npub mod auth;\npub mod channels;\npub mod web;\n");
        assert_eq!(add_modules(&out, &["auth"]), out);
    }

    #[test]
    fn the_provider_is_registered_after_configure() {
        let src = "pub fn configure() -> ApplicationBuilder {\n    Application::configure()\n        .with_auth(|auth, _| {})\n}\n";
        let out = register_provider(src).unwrap();
        assert!(out.contains(
            "    Application::configure()\n        .with_providers(|providers| {\n            providers.add(laravel_breeze::Breeze);\n        })\n        .with_auth"
        ));
        assert_eq!(register_provider(&out).unwrap(), out);
    }

    #[test]
    fn the_provider_joins_existing_providers() {
        let src = "    Application::configure()\n        .with_providers(|providers| {\n            providers.add(Other);\n        })\n";
        let out = register_provider(src).unwrap();
        assert!(out.contains(
            ".with_providers(|providers| {\n            providers.add(laravel_breeze::Breeze);\n            providers.add(Other);"
        ));
    }

    #[test]
    fn the_dependency_is_added_and_given_the_minijinja_feature() {
        let src = "[package]\nname = \"app\"\n\n[dependencies]\nlaravel-rust = \"0.3\"\nserde = \"1\"\n";
        let out = add_dependency(src, "0.3", false);
        assert!(out.contains("laravel-rust = \"0.3\"\nlaravel-rust-breeze = \"0.3\"\nserde = \"1\"\n"));

        let html = add_dependency(&out, "0.3", true);
        assert!(html.contains("laravel-rust-breeze = { version = \"0.3\", features = [\"minijinja\"] }"));
        assert_eq!(add_dependency(&html, "0.3", true), html);

        let path = "[dependencies]\nlaravel-rust-breeze = { path = \"../breeze\" }\n";
        assert!(
            add_dependency(path, "0.3", true)
                .contains("laravel-rust-breeze = { path = \"../breeze\", features = [\"minijinja\"] }")
        );
    }

    #[test]
    fn imports_join_existing_groups() {
        let src = "use laravel::auth::{Authenticatable, RememberToken};\nuse laravel::hash::PasswordHash;\n";
        assert_eq!(
            add_import(src, "laravel::auth", "MustVerifyEmail"),
            "use laravel::auth::{Authenticatable, MustVerifyEmail, RememberToken};\nuse laravel::hash::PasswordHash;\n"
        );
        assert_eq!(
            add_import(src, "laravel::mail", "Address"),
            "use laravel::auth::{Authenticatable, RememberToken};\nuse laravel::hash::PasswordHash;\nuse laravel::mail::Address;\n"
        );
    }

    #[test]
    fn the_vite_input_gets_the_html_entry_points() {
        let src = "        laravel({\n            input: 'resources/js/app.tsx',\n";
        assert_eq!(
            vite_config(src, Stack::Html).unwrap(),
            "        laravel({\n            input: ['resources/js/app.tsx', 'resources/css/app.css', 'resources/js/breeze.ts'],\n"
        );
        let list = "input: ['resources/css/app.css', 'resources/js/app.tsx'],";
        assert_eq!(
            vite_config(list, Stack::Html).unwrap(),
            "input: ['resources/css/app.css', 'resources/js/app.tsx', 'resources/js/breeze.ts'],"
        );
    }
}
