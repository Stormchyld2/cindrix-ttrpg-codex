//! Document identity that survives moves.
//!
//! A document with an `id` in its metadata keeps that id. Any other document (nearly all of the Foundation) gets a
//! tracked id, remembered outside the vault with its path and content hash. When a path disappears and the same
//! content appears elsewhere, the id moves with it. A document that is moved *and* edited between two looks cannot be
//! recognised and gets a new id; bookmarks also keep the path for that case.
use crate::error::Diagnostic;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap, HashSet};

pub fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct IdentityRegistry {
    /// tracked id → where it was last seen
    pub documents: BTreeMap<String, Tracked>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tracked {
    pub path: String,
    pub hash: String,
}

pub struct Seen<'a> {
    pub path: &'a str,
    pub hash: &'a str,
    /// `id` from the document's metadata.
    pub declared: Option<&'a str>,
}

#[derive(Debug, Default)]
pub struct Assigned {
    /// path → id
    pub ids: HashMap<String, String>,
    /// (from, to) pairs recognised as moves
    pub moved: Vec<(String, String)>,
    pub diagnostics: Vec<Diagnostic>,
}

impl IdentityRegistry {
    /// Give every document an id and update the registry. Entries for missing documents are kept, so a document that
    /// comes back (a vault on a disconnected drive, a branch switched back) gets its old id again.
    pub fn assign(&mut self, docs: &[Seen]) -> Assigned {
        let mut out = Assigned::default();
        let here: HashSet<&str> = docs.iter().map(|d| d.path).collect();
        let by_path: HashMap<String, String> = self.documents.iter().map(|(id, t)| (t.path.clone(), id.clone())).collect();
        let mut gone: HashMap<String, Vec<String>> = HashMap::new();
        for (id, t) in &self.documents {
            if !here.contains(t.path.as_str()) {
                gone.entry(t.hash.clone()).or_default().push(id.clone());
            }
        }
        let mut arrivals: HashMap<&str, usize> = HashMap::new();
        for d in docs.iter().filter(|d| !by_path.contains_key(d.path)) {
            *arrivals.entry(d.hash).or_default() += 1;
        }
        for d in docs {
            let id = if let Some(id) = by_path.get(d.path) {
                id.clone()
            } else if let Some([id]) = gone.get(d.hash).map(Vec::as_slice).filter(|_| arrivals[d.hash] == 1) {
                // One left, one arrived, same content: a move. Anything less clear gets a new id.
                out.moved.push((self.documents[id].path.clone(), d.path.to_string()));
                id.clone()
            } else {
                let mut n = 0;
                loop {
                    let id = format!("doc-{}", &hash(format!("{}\n{n}", d.path).as_bytes())[..16]);
                    if !self.documents.contains_key(&id) {
                        break id;
                    }
                    n += 1;
                }
            };
            self.documents.insert(id.clone(), Tracked { path: d.path.into(), hash: d.hash.into() });
            out.ids.insert(d.path.into(), id);
        }
        // Declared ids win when they are unique. When two documents claim one, neither gets it.
        let mut claims: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for d in docs {
            if let Some(id) = d.declared {
                claims.entry(id).or_default().push(d.path);
            }
        }
        for (id, paths) in claims {
            if let [path] = paths[..] {
                out.ids.insert(path.into(), id.into());
            } else {
                for p in &paths {
                    out.diagnostics.push(Diagnostic::error("meta.duplicate-id", format!("The id \"{id}\" is used by {} documents: {}. None of them can be opened by it.", paths.len(), paths.join(", "))).at(p.to_string()).line(1));
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn go(r: &mut IdentityRegistry, docs: &[(&str, &str, Option<&str>)]) -> Assigned {
        r.assign(&docs.iter().map(|(p, h, d)| Seen { path: p, hash: h, declared: *d }).collect::<Vec<_>>())
    }

    #[test]
    fn ids_survive_edits_moves_and_absence() {
        let mut r = IdentityRegistry::default();
        let a = go(&mut r, &[("a.md", "1", None), ("b.md", "2", None)]);
        let (ida, idb) = (a.ids["a.md"].clone(), a.ids["b.md"].clone());
        assert_ne!(ida, idb);
        assert_eq!(go(&mut r, &[("a.md", "1x", None), ("b.md", "2", None)]).ids["a.md"], ida, "edit");
        let m = go(&mut r, &[("a.md", "1x", None), ("New/b2.md", "2", None)]);
        assert_eq!((m.ids["New/b2.md"].clone(), m.moved.len()), (idb.clone(), 1), "move");
        go(&mut r, &[("a.md", "1x", None)]);
        assert_eq!(go(&mut r, &[("a.md", "1x", None), ("New/b2.md", "2", None)]).ids["New/b2.md"], idb, "came back");
        // A new document at the old path must not take over the moved document's id.
        let n = go(&mut r, &[("b.md", "9", None), ("New/b2.md", "2", None)]);
        assert_ne!(n.ids["b.md"], idb);
    }

    #[test]
    fn unclear_moves_get_new_ids() {
        let mut r = IdentityRegistry::default();
        let old = go(&mut r, &[("a.md", "same", None)]).ids["a.md"].clone();
        let n = go(&mut r, &[("b.md", "same", None), ("c.md", "same", None)]);
        assert!(n.moved.is_empty() && n.ids.values().all(|i| *i != old));
    }

    #[test]
    fn declared_ids_must_be_unique() {
        let mut r = IdentityRegistry::default();
        let a = go(&mut r, &[("a.md", "1", Some("g:one")), ("b.md", "2", Some("g:two")), ("c.md", "3", Some("g:two"))]);
        assert_eq!(a.ids["a.md"], "g:one");
        assert!(a.ids["b.md"].starts_with("doc-") && a.ids["c.md"].starts_with("doc-"));
        assert_eq!(a.diagnostics.len(), 2);
    }
}
