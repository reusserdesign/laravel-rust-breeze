//! The packages each stack adds to and removes from `package.json`.

use std::collections::BTreeMap;
use std::fmt;
use std::io;

use serde::de::{Deserializer, MapAccess, Visitor};
use serde_json::value::RawValue;

use super::{Stack, unpatchable};

struct Change {
    add: &'static [(&'static str, &'static str)],
    add_dev: &'static [(&'static str, &'static str)],
    remove: &'static [&'static str],
}

const fn change(stack: Stack) -> Change {
    match stack {
        Stack::React => Change {
            add: &[("@headlessui/react", "^2.2.10")],
            add_dev: &[("@tailwindcss/forms", "^0.5.11")],
            remove: &[],
        },
        Stack::Vue => Change {
            add: &[
                ("@inertiajs/vue3", "^3.8.0"),
                ("@vitejs/plugin-vue", "^6.1.1"),
                ("vue", "^3.5.47"),
            ],
            add_dev: &[("@tailwindcss/forms", "^0.5.11")],
            remove: &[
                "@inertiajs/react",
                "@types/react",
                "@types/react-dom",
                "@vitejs/plugin-react",
                "react",
                "react-dom",
            ],
        },
        Stack::Html => Change {
            add: &[("alpinejs", "^3.17.6")],
            add_dev: &[("@tailwindcss/forms", "^0.5.11"), ("@types/alpinejs", "^3.17.0")],
            remove: &[],
        },
        Stack::Api => Change {
            add: &[],
            add_dev: &[],
            remove: &[],
        },
    }
}

/// Adds and removes the stack's packages, keeping the order of `package.json`'s other keys and
/// sorting the dependencies, as Breeze does.
pub(super) fn update(src: &str, stack: Stack) -> io::Result<String> {
    let entries = parse(src).map_err(|error| unpatchable(format!("it isn't a JSON object: {error}")))?;
    let change = change(stack);

    let mut out: Vec<(String, String)> = entries
        .into_iter()
        .map(|(key, raw)| (key, raw.get().to_owned()))
        .collect();
    for (section, add) in [("dependencies", change.add), ("devDependencies", change.add_dev)] {
        let mut dependencies: BTreeMap<String, String> = match out.iter().find(|(key, _)| key == section) {
            Some((_, raw)) => serde_json::from_str(raw)
                .map_err(|error| unpatchable(format!("its {section} aren't a map of versions: {error}")))?,
            None => BTreeMap::new(),
        };
        for name in change.remove {
            dependencies.remove(*name);
        }
        for (name, version) in add {
            dependencies
                .entry((*name).to_owned())
                .or_insert_with(|| (*version).to_owned());
        }

        let pretty = pretty(&dependencies)?;
        match out.iter_mut().find(|(key, _)| key == section) {
            Some((_, raw)) => *raw = pretty,
            None => out.push((section.to_owned(), pretty)),
        }
    }

    let mut json = String::from("{\n");
    for (index, (key, raw)) in out.iter().enumerate() {
        json.push_str(&format!("    {}: {raw}", serde_json::to_string(key)?));
        if index + 1 < out.len() {
            json.push(',');
        }
        json.push('\n');
    }
    json.push_str("}\n");

    Ok(json)
}

/// Pretty-prints `value` with four spaces, indented to sit one level inside `package.json`.
fn pretty(value: &BTreeMap<String, String>) -> io::Result<String> {
    let mut buffer = Vec::new();
    let formatter = serde_json::ser::PrettyFormatter::with_indent(b"    ");
    let mut serializer = serde_json::Serializer::with_formatter(&mut buffer, formatter);
    serde::Serialize::serialize(value, &mut serializer)?;
    let text = String::from_utf8(buffer).map_err(io::Error::other)?;

    Ok(text.replace('\n', "\n    "))
}

/// The keys and raw values of a JSON object, in order.
fn parse(src: &str) -> serde_json::Result<Vec<(String, Box<RawValue>)>> {
    struct Entries;

    impl<'de> Visitor<'de> for Entries {
        type Value = Vec<(String, Box<RawValue>)>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a JSON object")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut entries = Vec::new();
            while let Some(entry) = map.next_entry::<String, Box<RawValue>>()? {
                entries.push(entry);
            }
            Ok(entries)
        }
    }

    let mut deserializer = serde_json::Deserializer::from_str(src);
    let entries = deserializer.deserialize_map(Entries)?;
    deserializer.end()?;

    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PACKAGE: &str = r#"{
    "private": true,
    "scripts": {
        "dev": "vp dev",
        "build": "vp build"
    },
    "dependencies": {
        "@inertiajs/react": "^3.8.0",
        "react": "^19.3.0"
    },
    "devDependencies": {
        "vite-plus": "1.8.0"
    }
}
"#;

    #[test]
    fn the_vue_stack_swaps_react_for_vue_and_keeps_the_other_keys_in_place() {
        let out = update(PACKAGE, Stack::Vue).unwrap();

        assert!(out.starts_with("{\n    \"private\": true,\n    \"scripts\": {\n        \"dev\": \"vp dev\",\n"));
        assert!(out.contains(
            "    \"dependencies\": {\n        \"@inertiajs/vue3\": \"^3.8.0\",\n        \"@vitejs/plugin-vue\": \"^6.1.1\",\n        \"vue\": \"^3.5.47\"\n    },\n"
        ));
        assert!(out.contains("\"@tailwindcss/forms\": \"^0.5.11\",\n        \"vite-plus\": \"1.8.0\""));
        assert!(!out.contains("react"));
    }

    #[test]
    fn versions_the_application_already_has_are_kept() {
        let src = PACKAGE.replace("\"vite-plus\": \"1.8.0\"", "\"@tailwindcss/forms\": \"^0.5.0\"");
        let out = update(&src, Stack::React).unwrap();

        assert!(out.contains("\"@tailwindcss/forms\": \"^0.5.0\""));
        assert!(out.contains("\"@headlessui/react\": \"^2.2.10\""));
    }
}
