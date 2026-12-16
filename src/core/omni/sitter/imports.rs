use super::spans::collect_cst_nodes;
use super::spans::node_span;
use super::spans::symbol_id;
use crate::core::omni::sitter::model::semantic::ImportBinding;
use crate::core::omni::sitter::model::semantic::SemanticModule;
use crate::core::omni::sitter::model::source::SourceFile;
use crate::core::omni::sitter::model::source::Span;
use tree_sitter::Node;

pub(in crate::core::omni) fn extract_imports(
    source: &SourceFile,
    root: Node,
) -> Vec<SemanticModule> {
    let mut modules = Vec::new();
    collect_cst_nodes(root, &mut |node| {
        if !matches!(
            node.kind(),
            "import_statement"
                | "import_declaration"
                | "import_from_statement"
                | "from_import_statement"
                | "use_declaration"
                | "preproc_include"
                | "export_statement"
        ) {
            return;
        }
        if node.kind() == "export_statement" && node.child_by_field_name("source").is_none() {
            return;
        }
        let span = node_span(source, node);
        for (index, name) in import_names(source, node).into_iter().enumerate() {
            modules.push(SemanticModule::new(
                symbol_id(source, 4, span.start + index as u32),
                source.id(),
                span,
                Some(name),
            ));
        }
    });
    modules
}

pub(in crate::core::omni) fn extract_import_bindings(
    source: &SourceFile,
    root: Node,
) -> Vec<ImportBinding> {
    let mut bindings = Vec::new();
    collect_cst_nodes(root, &mut |node| {
        if node.kind() == "import_declaration" {
            let import_text = crate::core::omni::lexer::node_text(source, node)
                .trim()
                .trim_start_matches("import")
                .trim()
                .trim_start_matches("static")
                .trim()
                .trim_end_matches(';')
                .trim();
            let is_static = crate::core::omni::lexer::node_text(source, node)
                .trim_start()
                .starts_with("import static ");
            let path_parts = import_text.split('.').collect::<Vec<_>>();
            let Some(last) = path_parts.last().copied() else {
                return;
            };
            let (source_path, imported_name, local_name) = if is_static {
                let source_path = path_parts[..path_parts.len().saturating_sub(1)].join(".");
                (source_path, last.to_owned(), last.to_owned())
            } else {
                (import_text.to_owned(), last.to_owned(), last.to_owned())
            };
            bindings.push(ImportBinding::new(
                source.id(),
                Span::new(
                    source.id(),
                    node.start_byte() as u32,
                    node.end_byte() as u32,
                ),
                source_path,
                imported_name,
                local_name,
            ));
            return;
        }
        if node.kind() == "import_from_statement" {
            let Some(module_node) = node.child_by_field_name("module_name") else {
                return;
            };
            let module_path = crate::core::omni::lexer::node_text(source, module_node)
                .trim()
                .to_owned();
            let mut cursor = node.walk();
            for item in node.named_children(&mut cursor) {
                if item == module_node {
                    continue;
                }
                if item.kind() == "aliased_import" {
                    let Some(imported_node) = item.child_by_field_name("name") else {
                        continue;
                    };
                    let imported = crate::core::omni::lexer::node_text(source, imported_node)
                        .rsplit('.')
                        .next()
                        .unwrap_or_default()
                        .to_owned();
                    let local = item
                        .child_by_field_name("alias")
                        .map(|alias| crate::core::omni::lexer::node_text(source, alias))
                        .unwrap_or(&imported)
                        .to_owned();
                    bindings.push(ImportBinding::new(
                        source.id(),
                        Span::new(
                            source.id(),
                            item.start_byte() as u32,
                            item.end_byte() as u32,
                        ),
                        module_path.clone(),
                        imported,
                        local,
                    ));
                } else if matches!(item.kind(), "dotted_name" | "identifier") {
                    let imported = crate::core::omni::lexer::node_text(source, item)
                        .rsplit('.')
                        .next()
                        .unwrap_or_default()
                        .to_owned();
                    bindings.push(ImportBinding::new(
                        source.id(),
                        Span::new(
                            source.id(),
                            item.start_byte() as u32,
                            item.end_byte() as u32,
                        ),
                        module_path.clone(),
                        imported.clone(),
                        imported,
                    ));
                }
            }
            return;
        }
        if node.kind() == "export_statement" {
            let Some(source_node) = node.child_by_field_name("source") else {
                return;
            };
            let import_path = crate::core::omni::lexer::node_text(source, source_node)
                .trim_matches(['\'', '"'])
                .to_owned();
            let mut specifiers = Vec::new();
            collect_named_kind(node, "export_specifier", &mut specifiers);
            for specifier in specifiers {
                let Some(imported_node) = specifier
                    .child_by_field_name("name")
                    .or_else(|| specifier.child_by_field_name("local"))
                else {
                    continue;
                };
                let imported =
                    crate::core::omni::lexer::node_text(source, imported_node).to_owned();
                let local = specifier
                    .child_by_field_name("alias")
                    .or_else(|| specifier.child_by_field_name("exported"))
                    .map(|alias| crate::core::omni::lexer::node_text(source, alias))
                    .unwrap_or(&imported)
                    .to_owned();
                bindings.push(ImportBinding::new(
                    source.id(),
                    Span::new(
                        source.id(),
                        specifier.start_byte() as u32,
                        specifier.end_byte() as u32,
                    ),
                    import_path.clone(),
                    imported,
                    local,
                ));
            }
            return;
        }
        if node.kind() == "import_statement" && node.child_by_field_name("source").is_none() {
            let mut cursor = node.walk();
            for item in node.named_children(&mut cursor) {
                if item.kind() == "aliased_import" {
                    let Some(module_node) = item.child_by_field_name("name") else {
                        continue;
                    };
                    let module_path =
                        crate::core::omni::lexer::node_text(source, module_node).to_owned();
                    let local = item
                        .child_by_field_name("alias")
                        .map(|alias| crate::core::omni::lexer::node_text(source, alias))
                        .unwrap_or_else(|| module_path.rsplit('.').next().unwrap_or_default())
                        .to_owned();
                    bindings.push(ImportBinding::new(
                        source.id(),
                        Span::new(
                            source.id(),
                            item.start_byte() as u32,
                            item.end_byte() as u32,
                        ),
                        module_path,
                        "*",
                        local,
                    ));
                } else if matches!(item.kind(), "dotted_name" | "identifier") {
                    let module_path = crate::core::omni::lexer::node_text(source, item).to_owned();
                    let local = module_path
                        .rsplit('.')
                        .next()
                        .unwrap_or_default()
                        .to_owned();
                    bindings.push(ImportBinding::new(
                        source.id(),
                        Span::new(
                            source.id(),
                            item.start_byte() as u32,
                            item.end_byte() as u32,
                        ),
                        module_path,
                        "*",
                        local,
                    ));
                }
            }
            return;
        }
        if node.kind() != "import_statement" {
            return;
        }
        let Some(source_node) = node.child_by_field_name("source") else {
            return;
        };
        let import_path = crate::core::omni::lexer::node_text(source, source_node)
            .trim_matches(['\'', '"'])
            .to_owned();
        let mut specifiers = Vec::new();
        collect_import_specifiers(node, &mut specifiers);
        for specifier in specifiers {
            let (imported, local) = match specifier.kind() {
                "import_specifier" => {
                    let imported = specifier
                        .child_by_field_name("imported")
                        .or_else(|| specifier.child_by_field_name("name"))
                        .map(|name| crate::core::omni::lexer::node_text(source, name))
                        .unwrap_or_default()
                        .to_owned();
                    let local = specifier
                        .child_by_field_name("local")
                        .or_else(|| specifier.child_by_field_name("alias"))
                        .or_else(|| specifier.child_by_field_name("name"))
                        .map(|name| crate::core::omni::lexer::node_text(source, name))
                        .unwrap_or_default()
                        .to_owned();
                    (imported, local)
                }
                "namespace_import" => {
                    let local = specifier
                        .named_children(&mut specifier.walk())
                        .last()
                        .map(|name| crate::core::omni::lexer::node_text(source, name))
                        .unwrap_or_default()
                        .to_owned();
                    ("*".to_owned(), local)
                }
                "identifier" => {
                    let local = crate::core::omni::lexer::node_text(source, specifier).to_owned();
                    ("default".to_owned(), local)
                }
                _ => continue,
            };
            if !local.is_empty() {
                bindings.push(ImportBinding::new(
                    source.id(),
                    Span::new(
                        source.id(),
                        specifier.start_byte() as u32,
                        specifier.end_byte() as u32,
                    ),
                    import_path.clone(),
                    imported,
                    local,
                ));
            }
        }
    });
    bindings
}

pub(super) fn import_names(source: &SourceFile, node: Node) -> Vec<String> {
    let source_name = node.child_by_field_name("source");
    let mut names = if let Some(source_name) = source_name {
        vec![crate::core::omni::lexer::node_text(source, source_name).to_owned()]
    } else if node.kind() == "import_statement" {
        let mut cursor = node.walk();
        node.named_children(&mut cursor)
            .filter_map(|child| match child.kind() {
                "aliased_import" => child.child_by_field_name("name"),
                "dotted_name" => Some(child),
                _ => None,
            })
            .map(|child| crate::core::omni::lexer::node_text(source, child).to_owned())
            .collect::<Vec<_>>()
    } else {
        node.child_by_field_name("module_name")
            .or_else(|| node.child_by_field_name("path"))
            .or_else(|| node.child_by_field_name("argument"))
            .or_else(|| node.child_by_field_name("name"))
            .map(|value| vec![crate::core::omni::lexer::node_text(source, value).to_owned()])
            .unwrap_or_else(|| vec![crate::core::omni::lexer::node_text(source, node).to_owned()])
    };
    names.iter_mut().for_each(|name| {
        *name = name
            .trim()
            .strip_prefix("import ")
            .or_else(|| name.trim().strip_prefix("static import "))
            .or_else(|| name.trim().strip_prefix("use "))
            .or_else(|| name.trim().strip_prefix("#include "))
            .unwrap_or(name.trim())
            .trim_end_matches(';')
            .trim()
            .trim_matches(['\'', '"', '<', '>'])
            .to_owned();
    });
    names.retain(|name| !name.is_empty());
    names
}

pub(super) fn collect_import_specifiers<'tree>(
    node: Node<'tree>,
    specifiers: &mut Vec<Node<'tree>>,
) {
    if node.kind() == "import_specifier"
        || node.kind() == "namespace_import"
        || node.kind() == "identifier"
            && node
                .parent()
                .is_some_and(|parent| parent.kind() == "import_clause")
    {
        specifiers.push(node);
        return;
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        collect_import_specifiers(child, specifiers);
    }
}

pub(super) fn collect_named_kind<'tree>(
    node: Node<'tree>,
    kind: &str,
    matches: &mut Vec<Node<'tree>>,
) {
    if node.kind() == kind {
        matches.push(node);
        return;
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        collect_named_kind(child, kind, matches);
    }
}

pub(super) fn is_import_node(node: Node) -> bool {
    matches!(
        node.kind(),
        "import_statement"
            | "import_declaration"
            | "import_from_statement"
            | "from_import_statement"
            | "use_declaration"
            | "preproc_include"
            | "export_statement"
    )
}

pub(super) fn has_import_ancestor(node: Node) -> bool {
    let mut current = Some(node);
    while let Some(candidate) = current {
        if is_import_node(candidate) {
            return true;
        }
        current = candidate.parent();
    }
    false
}
