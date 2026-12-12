use std::{collections::HashSet, rc::Rc};

use super::{
    objects::{Object, Objects},
    syntax::{Ref, Value},
};

pub(in crate::desktop::pdf) fn visit<'a>(
    objects: &Objects<'a>,
    mut page: impl FnMut(&Value, Option<&Value>) -> Option<()>,
) -> Option<usize> {
    let root = objects.get(objects.index.root)?;
    if root.value.get(b"Type")?.name()? != b"Catalog" {
        return None;
    }
    let Value::Ref(start) = root.value.get(b"Pages")? else {
        return None;
    };
    let mut pending: Vec<(Ref, Option<Rc<Object<'a>>>, usize)> = vec![(*start, None, 0)];
    let mut visited = HashSet::new();
    let mut count = 0;
    while let Some((reference, parent, depth)) = pending.pop() {
        if depth >= 128 || !visited.insert(reference) {
            return None;
        }
        let current = objects.get(reference)?;
        let owner = if current.value.get(b"Resources").is_some() {
            Some(current.clone())
        } else {
            parent
        };
        match current.value.get(b"Type")?.name()? {
            b"Page" => {
                let resources = owner.as_ref().and_then(|obj| obj.value.get(b"Resources"));
                page(&current.value, resources)?;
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
                        pending.push((*reference, owner.clone(), depth + 1));
                    }
                    Some(())
                })?;
            }
            _ => return None,
        }
    }
    Some(count)
}
