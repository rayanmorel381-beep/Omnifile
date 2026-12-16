use super::super::layout::geometry::Rect;
use std::{collections::HashSet, rc::Rc};

use super::{
    objects::{Object, Objects},
    syntax::{Ref, Value},
};

struct PendingPage<'a> {
    reference: Ref,
    parent: Option<Rc<Object<'a>>>,
    inherited_box: Option<Rect>,
    depth: usize,
}

pub(in crate::desktop::pdf) fn visit<'a>(
    objects: &Objects<'a>,
    collect_layout: bool,
    mut page: impl FnMut(&Value, Option<&Value>, Option<Rect>) -> Option<()>,
) -> Option<usize> {
    let root = objects.get(objects.index.root)?;
    if root.value.get(b"Type")?.name()? != b"Catalog" {
        return None;
    }
    let Value::Ref(start) = root.value.get(b"Pages")? else {
        return None;
    };
    let mut pending = vec![PendingPage {
        reference: *start,
        parent: None,
        inherited_box: None,
        depth: 0,
    }];
    let mut visited = HashSet::new();
    let mut count = 0;
    while let Some(PendingPage {
        reference,
        parent,
        inherited_box,
        depth,
    }) = pending.pop()
    {
        if depth >= 128 || !visited.insert(reference) {
            return None;
        }
        let current = objects.get(reference)?;
        let owner = if current.value.get(b"Resources").is_some() {
            Some(current.clone())
        } else {
            parent
        };
        let page_box = collect_layout
            .then(|| {
                current
                    .value
                    .get(b"MediaBox")
                    .and_then(|value| objects.with_value(value, media_box))
                    .or(inherited_box)
            })
            .flatten();
        match current.value.get(b"Type")?.name()? {
            b"Page" => {
                let resources = owner.as_ref().and_then(|obj| obj.value.get(b"Resources"));
                page(&current.value, resources, page_box)?;
                count += 1;
            }
            b"Pages" => {
                objects.with_value(current.value.get(b"Kids")?, |kids| {
                    let kids = kids.array()?;
                    if pending.len().checked_add(kids.len())? > objects.index.entries.len() {
                        return None;
                    }
                    for child in kids.iter().rev() {
                        let Value::Ref(reference) = child else {
                            return None;
                        };
                        pending.push(PendingPage {
                            reference: *reference,
                            parent: owner.clone(),
                            inherited_box: page_box,
                            depth: depth + 1,
                        });
                    }
                    Some(())
                })?;
            }
            _ => return None,
        }
    }
    Some(count)
}

fn media_box(value: &Value) -> Option<Rect> {
    let [a, b, c, d] = value.array()? else {
        return None;
    };
    let (a, b, c, d) = (a.real()?, b.real()?, c.real()?, d.real()?);
    Some(Rect([a.min(c), b.min(d), a.max(c), b.max(d)]))
}
