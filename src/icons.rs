//! The Phosphor icons that `Hearth.Design` does not have.

/// The path data of an icon; empty for a name without one.
pub fn path(name: &str) -> &'static str {
    match name {
        "arrow-counter-clockwise" => path_data(include_str!(
            "../assets/phosphor/arrow-counter-clockwise-bold.svg"
        )),
        "copy" => path_data(include_str!("../assets/phosphor/copy-bold.svg")),
        "folder" => path_data(include_str!("../assets/phosphor/folder-fill.svg")),
        "magnifying-glass" => {
            path_data(include_str!("../assets/phosphor/magnifying-glass-bold.svg"))
        }
        "prohibit" => path_data(include_str!("../assets/phosphor/prohibit-bold.svg")),
        "selection-plus" => path_data(include_str!("../assets/phosphor/selection-plus-bold.svg")),
        "sort-ascending" => path_data(include_str!("../assets/phosphor/sort-ascending-bold.svg")),
        "tag" => path_data(include_str!("../assets/phosphor/tag-bold.svg")),
        "textbox" => path_data(include_str!("../assets/phosphor/textbox-bold.svg")),
        _ => "",
    }
}

fn path_data(svg: &'static str) -> &'static str {
    svg.split_once(" d=\"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map_or("", |(path, _)| path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_icon_has_a_path() {
        for name in [
            "arrow-counter-clockwise",
            "copy",
            "folder",
            "magnifying-glass",
            "prohibit",
            "selection-plus",
            "sort-ascending",
            "tag",
            "textbox",
        ] {
            assert!(path(name).starts_with('M'), "{name}");
        }
        assert_eq!(path("unknown"), "");
    }
}
