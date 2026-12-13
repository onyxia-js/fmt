use std::{
    collections::BTreeSet,
    path::{Component, Path, PathBuf},
};

use globset::{GlobBuilder, GlobSetBuilder};
use ignore::{
    WalkBuilder,
    gitignore::{Gitignore, GitignoreBuilder},
};
use oxc_adapter::SourceKind;

pub fn supports(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension == "tsrx")
        || SourceKind::from_path(path).is_ok()
}

pub fn read_ignores(cwd: &Path, paths: &[PathBuf]) -> Result<Vec<Gitignore>, ignore::Error> {
    let default = cwd.join(".prettierignore");
    let paths = if paths.is_empty() && default.is_file() {
        std::slice::from_ref(&default)
    } else {
        paths
    };
    paths
        .iter()
        .map(|path| {
            let (matcher, error) = Gitignore::new(cwd.join(path));
            error.map_or(Ok(matcher), Err)
        })
        .collect()
}

pub fn is_ignored(ignores: &[Gitignore], path: &Path, is_dir: bool) -> bool {
    ignores.iter().any(|matcher| {
        path.strip_prefix(matcher.path()).is_ok_and(|relative| {
            matcher
                .matched_path_or_any_parents(relative, is_dir)
                .is_ignore()
        })
    })
}

fn excluded(path: &Path, with_node_modules: bool) -> bool {
    path.components().any(|part| {
        matches!(part, Component::Normal(name) if name == ".git" || (!with_node_modules && name == "node_modules"))
    })
}

pub fn files(
    cwd: &Path,
    paths: &[PathBuf],
    mut ignores: Vec<Gitignore>,
    with_node_modules: bool,
) -> Result<BTreeSet<PathBuf>, Box<dyn std::error::Error>> {
    let mut roots = BTreeSet::new();
    let mut patterns = GlobSetBuilder::new();
    let mut negative_patterns = GitignoreBuilder::new(cwd);
    let mut has_include = false;
    for path in paths {
        if path.components().any(|part| part == Component::ParentDir) {
            return Err(format!("{}: PATH must not contain \"..\"", path.display()).into());
        }
        let input = cwd.join(path);
        if let Some(pattern) = path.to_str().and_then(|text| text.strip_prefix('!')) {
            negative_patterns.add_line(None, pattern.strip_prefix("./").unwrap_or(pattern))?;
        } else if input.exists() {
            has_include = true;
            roots.insert(input);
        } else {
            has_include = true;
            if let Some(pattern) = input.strip_prefix(cwd).ok().and_then(Path::to_str)
                && pattern.contains(['*', '?', '[', '{'])
            {
                patterns.add(GlobBuilder::new(pattern).literal_separator(true).build()?);
            }
        }
    }
    if !has_include {
        roots.insert(cwd.to_path_buf());
    }
    ignores.push(negative_patterns.build()?);
    let patterns = patterns.build()?;
    let mut selected = BTreeSet::new();
    for (root, filter_globs) in roots
        .iter()
        .map(|path| (path.as_path(), false))
        .chain((!patterns.is_empty()).then_some((cwd, true)))
    {
        let is_dir = root.is_dir();
        if excluded(root, with_node_modules)
            || is_ignored(&ignores, root, is_dir)
            || git_ignores_root(cwd, root, is_dir)?
        {
            continue;
        }
        let mut walker = WalkBuilder::new(root);
        walker.hidden(false).ignore(false).require_git(false);
        walker.filter_entry(move |entry| !excluded(entry.path(), with_node_modules));
        for entry in walker.build() {
            let entry = entry?;
            let path = entry.path();
            if entry.file_type().is_some_and(|kind| kind.is_file())
                && supports(path)
                && !is_ignored(&ignores, path, false)
                && (!filter_globs
                    || path
                        .strip_prefix(cwd)
                        .is_ok_and(|relative| patterns.is_match(relative)))
            {
                selected.insert(path.to_path_buf());
            }
        }
    }
    Ok(selected)
}

// WalkBuilder does not apply parent ignore rules to an explicitly supplied root.
fn git_ignores_root(cwd: &Path, root: &Path, is_dir: bool) -> Result<bool, ignore::Error> {
    for parent in root
        .ancestors()
        .skip(1)
        .take_while(|parent| parent.starts_with(cwd))
    {
        let ignore_file = parent.join(".gitignore");
        if !ignore_file.is_file() {
            continue;
        }
        let (matcher, error) = Gitignore::new(ignore_file);
        if let Some(error) = error {
            return Err(error);
        }
        let rule = matcher.matched_path_or_any_parents(root, is_dir);
        if !rule.is_none() {
            return Ok(rule.is_ignore());
        }
    }
    Ok(false)
}
