use std::collections::BTreeMap;

use crate::core::omni::{
    errors::{ExchangeError, ExchangeResult},
    geometry::{GeometryPart, Mesh, Vertex},
};

pub(super) const MAX_VERTICES: usize = 250_000;
pub(super) const MAX_INDICES: usize = 1_500_000;
pub(super) type FaceRef = (usize, Option<usize>, Option<usize>);

#[derive(Default)]
pub(super) struct Group {
    pub name: String,
    pub mesh: Mesh,
    keys: BTreeMap<FaceRef, u32>,
}

impl Group {
    pub fn add(&mut self, key: FaceRef, vertex: Vertex) -> ExchangeResult<()> {
        let i = match self.keys.get(&key) {
            Some(&index) => index,
            None => {
                if self.mesh.vertices.len() >= MAX_VERTICES {
                    return Err(ExchangeError::Invalid("OBJ group vertex limit exceeded"));
                }
                let index = self.mesh.vertices.len() as u32;
                self.mesh.vertices.push(vertex);
                self.keys.insert(key, index);
                index
            }
        };
        self.mesh.indices.push(i);
        Ok(())
    }

    pub fn finish(self, index: usize) -> GeometryPart {
        GeometryPart {
            id: format!("mesh_{index}"),
            name: if self.name.is_empty() {
                "OBJ mesh".into()
            } else {
                self.name
            },
            mesh: Some(self.mesh),
            ..Default::default()
        }
    }
}
