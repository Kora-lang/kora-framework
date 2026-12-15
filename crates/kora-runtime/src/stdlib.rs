//! Expanded Kora Standard Library: Safe Jailed Filesystem (`KoraFs`), OS/System (`KoraOs`),
//! Math & Statistics (`KoraMath`), and Core Algorithms (`KoraAlgo`).

use std::collections::{BTreeMap, VecDeque};
use std::fs;
use std::path::{Component, Path, PathBuf};

/// CWE-22 jailed filesystem helper restricting every path strictly beneath `root`.
#[derive(Debug, Clone)]
pub struct KoraFs {
    root: PathBuf,
}

impl KoraFs {
    pub fn jailed(root: impl AsRef<Path>) -> Result<Self, String> {
        fs::create_dir_all(root.as_ref()).map_err(|e| format!("failed creating fs root: {e}"))?;
        let canonical = fs::canonicalize(root.as_ref())
            .map_err(|e| format!("failed canonicalizing fs root: {e}"))?;
        Ok(Self { root: canonical })
    }

    fn resolve(&self, rel: &str) -> Result<PathBuf, String> {
        let p = Path::new(rel);
        let mut out = self.root.clone();
        for comp in p.components() {
            match comp {
                Component::Normal(seg) => out.push(seg),
                Component::CurDir => {}
                Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                    return Err(format!("forbidden path traversal component in '{rel}'"));
                }
            }
        }
        Ok(out)
    }

    pub fn write_atomic(&self, rel_path: &str, data: &[u8]) -> Result<(), String> {
        let dest = self.resolve(rel_path)?;
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("mkdir failed: {e}"))?;
        }
        let tmp = dest.with_extension("kora.tmp");
        fs::write(&tmp, data).map_err(|e| format!("temp write failed: {e}"))?;
        fs::rename(&tmp, &dest).map_err(|e| format!("atomic rename failed: {e}"))
    }

    pub fn read_to_string(&self, rel_path: &str) -> Result<String, String> {
        let path = self.resolve(rel_path)?;
        fs::read_to_string(&path).map_err(|e| format!("read failed: {e}"))
    }

    pub fn list_files(&self, rel_dir: &str) -> Result<Vec<String>, String> {
        let dir = self.resolve(rel_dir)?;
        let mut results = Vec::new();
        for entry in fs::read_dir(&dir).map_err(|e| format!("read_dir failed: {e}"))? {
            let e = entry.map_err(|e| e.to_string())?;
            if let Some(name) = e.file_name().to_str() {
                results.push(name.to_string());
            }
        }
        results.sort();
        Ok(results)
    }
}

/// Operating System & Runtime Environment inspection utilities.
pub struct KoraOs;

impl KoraOs {
    pub fn available_parallelism() -> usize {
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
    }

    pub fn os_name() -> &'static str {
        std::env::consts::OS
    }

    pub fn arch() -> &'static str {
        std::env::consts::ARCH
    }

    pub fn env_or(key: &str, default: &str) -> String {
        std::env::var(key).unwrap_or_else(|_| default.to_string())
    }
}

/// Numerical, Statistical, and Vector Math library for Kora.
pub struct KoraMath;

impl KoraMath {
    pub fn clamp(val: f64, min: f64, max: f64) -> f64 {
        val.max(min).min(max)
    }

    pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
        a + (b - a) * t
    }

    pub fn gcd(mut a: u64, mut b: u64) -> u64 {
        while b != 0 {
            let t = b;
            b = a % b;
            a = t;
        }
        a
    }

    pub fn lcm(a: u64, b: u64) -> u64 {
        if a == 0 || b == 0 {
            0
        } else {
            (a / Self::gcd(a, b)).saturating_mul(b)
        }
    }

    pub fn mean(values: &[f64]) -> Option<f64> {
        if values.is_empty() {
            return None;
        }
        Some(values.iter().sum::<f64>() / (values.len() as f64))
    }

    pub fn median(values: &[f64]) -> Option<f64> {
        if values.is_empty() {
            return None;
        }
        let mut sorted = values.to_vec();
        sorted.sort_by(|a, b| a.total_cmp(b));
        let mid = sorted.len() / 2;
        if sorted.len().is_multiple_of(2) {
            Some((sorted[mid - 1] + sorted[mid]) / 2.0)
        } else {
            Some(sorted[mid])
        }
    }

    pub fn std_dev(values: &[f64]) -> Option<f64> {
        let m = Self::mean(values)?;
        let var = values.iter().map(|v| (v - m).powi(2)).sum::<f64>() / (values.len() as f64);
        Some(var.sqrt())
    }

    pub fn cosine_similarity(a: &[f64], b: &[f64]) -> Result<f64, String> {
        if a.len() != b.len() || a.is_empty() {
            return Err("vectors must be non-empty and equal length".to_string());
        }
        let dot: f64 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
        let norm_a = a.iter().map(|x| x * x).sum::<f64>().sqrt();
        let norm_b = b.iter().map(|x| x * x).sum::<f64>().sqrt();
        if norm_a == 0.0 || norm_b == 0.0 {
            return Ok(0.0);
        }
        Ok(dot / (norm_a * norm_b))
    }
}

/// Core Graph, String, and Ordering Algorithms for Kora.
pub struct KoraAlgo;

impl KoraAlgo {
    /// Kahn's topological sort over directed edges `(node -> dependencies)`. Detects cycles cleanly.
    pub fn topological_sort(graph: &BTreeMap<String, Vec<String>>) -> Result<Vec<String>, String> {
        let mut indegree: BTreeMap<String, usize> = BTreeMap::new();
        let mut dependents: BTreeMap<String, Vec<String>> = BTreeMap::new();

        for (node, deps) in graph {
            indegree.entry(node.clone()).or_insert(0);
            for dep in deps {
                indegree.entry(dep.clone()).or_insert(0);
                *indegree.get_mut(node).unwrap() += 1;
                dependents
                    .entry(dep.clone())
                    .or_default()
                    .push(node.clone());
            }
        }

        let mut queue: VecDeque<String> = indegree
            .iter()
            .filter(|&(_, &deg)| deg == 0)
            .map(|(k, _)| k.clone())
            .collect();
        let mut order = Vec::with_capacity(indegree.len());

        while let Some(u) = queue.pop_front() {
            order.push(u.clone());
            if let Some(nexts) = dependents.get(&u) {
                for v in nexts {
                    if let Some(d) = indegree.get_mut(v) {
                        *d -= 1;
                        if *d == 0 {
                            queue.push_back(v.clone());
                        }
                    }
                }
            }
        }

        if order.len() != indegree.len() {
            return Err("dependency cycle detected in graph".to_string());
        }
        Ok(order)
    }

    /// Computes exact Levenshtein edit distance between two UTF-8 strings.
    pub fn levenshtein_distance(a: &str, b: &str) -> usize {
        let av: Vec<char> = a.chars().collect();
        let bv: Vec<char> = b.chars().collect();
        let mut prev: Vec<usize> = (0..=bv.len()).collect();
        let mut curr = vec![0usize; bv.len() + 1];

        for (i, &ac) in av.iter().enumerate() {
            curr[0] = i + 1;
            for (j, &bc) in bv.iter().enumerate() {
                let cost = usize::from(ac != bc);
                curr[j + 1] = (prev[j + 1] + 1).min(curr[j] + 1).min(prev[j] + cost);
            }
            std::mem::swap(&mut prev, &mut curr);
        }
        prev[bv.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jailed_fs_blocks_traversal_and_writes_atomically() {
        let dir = std::env::temp_dir().join("kora_stdlib_fs_test");
        let _ = fs::remove_dir_all(&dir);
        let kfs = KoraFs::jailed(&dir).unwrap();
        assert!(kfs.write_atomic("../escape.txt", b"bad").is_err());
        kfs.write_atomic("notes/hello.txt", b"kora").unwrap();
        assert_eq!(kfs.read_to_string("notes/hello.txt").unwrap(), "kora");
        assert_eq!(kfs.list_files("notes").unwrap(), vec!["hello.txt"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn math_os_and_algorithms_work() {
        assert!(KoraOs::available_parallelism() >= 1);
        assert_eq!(KoraMath::gcd(48, 18), 6);
        assert_eq!(KoraMath::lcm(12, 18), 36);
        assert_eq!(KoraMath::median(&[10.0, 2.0, 4.0, 8.0]), Some(6.0));
        assert!(
            (KoraMath::cosine_similarity(&[1.0, 0.0], &[1.0, 0.0]).unwrap() - 1.0).abs() < 1e-9
        );

        let mut dag = BTreeMap::new();
        dag.insert("app".into(), vec!["http".into(), "orm".into()]);
        dag.insert("http".into(), vec!["core".into()]);
        dag.insert("orm".into(), vec!["core".into()]);
        dag.insert("core".into(), vec![]);
        let order = KoraAlgo::topological_sort(&dag).unwrap();
        assert_eq!(order[0], "core");
        assert_eq!(order[3], "app");

        assert_eq!(KoraAlgo::levenshtein_distance("kora", "koras"), 1);
        assert_eq!(KoraAlgo::levenshtein_distance("kitten", "sitting"), 3);
    }
}
