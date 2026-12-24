use crate::{app::Host, core};

#[derive(Default)]
pub struct Index {
    rows: Vec<(String, String, Option<usize>)>,
    pub counts: Vec<usize>,
}

impl Index {
    pub fn new(hosts: &[Host], groups: &[String]) -> Self {
        let mut counts = vec![0; groups.len()];
        let rows = hosts
            .iter()
            .map(|h| {
                let group = h.group.map_or("", |i| {
                    counts[i] += 1;
                    groups[i].as_str()
                });
                let fields = format!(
                    "{}@{} {} {} {} {}",
                    h.user,
                    h.address,
                    h.tags,
                    group,
                    h.os,
                    h.port.map_or_else(String::new, |v| v.to_string())
                );
                (h.name.to_lowercase(), fields.to_lowercase(), h.group)
            })
            .collect();
        Self { rows, counts }
    }

    pub fn find(&self, text: &str, group: Option<usize>) -> Vec<usize> {
        let query = text
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        let mut hits = Vec::new();
        for (i, (name, fields, g)) in self.rows.iter().enumerate() {
            if group.is_some() && group != *g {
                continue;
            }
            let rank = if query.is_empty() {
                1
            } else {
                core::rank(name, fields, &query)
            };
            if rank > 0 {
                hits.push((-rank, i))
            }
        }
        if !query.is_empty() {
            hits.sort_unstable()
        }
        hits.into_iter().map(|(_, i)| i).collect()
    }
}
