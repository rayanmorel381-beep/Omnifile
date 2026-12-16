use tree_sitter::{Node, Tree};

pub(super) struct CstDocument<'a> {
    pub(super) tree: Tree,
    pub(super) source: &'a str,
}

impl<'a> CstDocument<'a> {
    pub(super) fn root_node(&self) -> Node<'_> {
        self.tree.root_node()
    }

    pub(super) fn check(
        &self,
        max_depth: usize,
        max_nodes: usize,
    ) -> Result<usize, (usize, String)> {
        let root = self.root_node();
        let mut count = 0;
        walk(root, |node, _, depth, _| {
            count += 1;
            let message = if depth > max_depth || count > max_nodes {
                "source syntax tree exceeds the configured complexity limit".to_owned()
            } else if node.is_missing() {
                format!("missing {}", node.kind())
            } else if node.is_error() {
                "unexpected syntax".to_owned()
            } else {
                return Ok(());
            };
            Err((node.start_byte(), message))
        })?;
        Ok(count)
    }
}

pub(super) fn walk<E>(
    root: Node<'_>,
    mut visit: impl FnMut(Node<'_>, Option<usize>, usize, Option<&'static str>) -> Result<(), E>,
) -> Result<(), E> {
    let mut cursor = root.walk();
    let mut parents = Vec::new();
    let mut index = 0;
    loop {
        visit(
            cursor.node(),
            parents.last().copied(),
            parents.len(),
            cursor.field_name(),
        )?;
        let current = index;
        index += 1;
        if cursor.goto_first_child() {
            parents.push(current);
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return Ok(());
            }
            parents.pop();
        }
    }
}
