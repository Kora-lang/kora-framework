//! Supply-Chain Security & Workspace Monorepo Orchestration for `kora-pkg`.
//!
//! Provides CycloneDX 1.5 SBOM generation, HMAC-SHA256 package signing & SLSA build provenance,
//! SemVer vulnerability auditing, and topological workspace dependency resolution.

use crate::{KoraLockfile, SemVer};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, VecDeque};

type HmacSha256 = Hmac<Sha256>;

/// Workspace Monorepo member descriptor for topological build ordering.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceMember {
    pub name: String,
    pub path: String,
    pub local_deps: Vec<String>,
}

/// Resolves multi-package Kora workspaces into a cycle-free build order.
pub struct WorkspaceResolver;

impl WorkspaceResolver {
    pub fn resolve_build_order(members: &[WorkspaceMember]) -> Result<Vec<String>, String> {
        let mut indegree: BTreeMap<String, usize> = BTreeMap::new();
        let mut dependents: BTreeMap<String, Vec<String>> = BTreeMap::new();

        for m in members {
            indegree.entry(m.name.clone()).or_insert(0);
            for dep in &m.local_deps {
                indegree.entry(dep.clone()).or_insert(0);
                *indegree.get_mut(&m.name).unwrap() += 1;
                dependents
                    .entry(dep.clone())
                    .or_default()
                    .push(m.name.clone());
            }
        }

        let mut q: VecDeque<String> = indegree
            .iter()
            .filter(|&(_, &deg)| deg == 0)
            .map(|(k, _)| k.clone())
            .collect();
        let mut order = Vec::with_capacity(indegree.len());

        while let Some(node) = q.pop_front() {
            order.push(node.clone());
            if let Some(nexts) = dependents.get(&node) {
                for v in nexts {
                    if let Some(d) = indegree.get_mut(v) {
                        *d -= 1;
                        if *d == 0 {
                            q.push_back(v.clone());
                        }
                    }
                }
            }
        }

        if order.len() != indegree.len() {
            return Err("circular workspace dependency cycle detected".to_string());
        }
        Ok(order)
    }
}

/// Generates a CycloneDX 1.5 JSON Software Bill of Materials (SBOM) from a `KoraLockfile`.
pub fn generate_cyclonedx_sbom(
    project_name: &str,
    project_version: &str,
    lock: &KoraLockfile,
) -> String {
    let components: Vec<serde_json::Value> = lock
        .package
        .iter()
        .map(|p| {
            serde_json::json!({
                "type": "library",
                "name": p.name,
                "version": p.version,
                "purl": format!("pkg:kora/{}@{}", p.name, p.version),
                "hashes": [
                    { "alg": "SHA-256", "content": p.checksum }
                ]
            })
        })
        .collect();

    let sbom = serde_json::json!({
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "version": 1,
        "metadata": {
            "component": {
                "type": "application",
                "name": project_name,
                "version": project_version,
                "purl": format!("pkg:kora/{project_name}@{project_version}")
            }
        },
        "components": components
    });
    serde_json::to_string_pretty(&sbom).unwrap()
}

/// SLSA-style Build Provenance attestation metadata for reproducible Kora artifacts.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BuildProvenance {
    pub package_name: String,
    pub version: String,
    pub artifact_sha256: String,
    pub source_commit: String,
    pub builder_id: String,
    pub reproducible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignedProvenance {
    pub provenance: BuildProvenance,
    pub signature_hex: String,
}

/// Cryptographic package & provenance signer/verifier (HMAC-SHA256, constant-time verify).
pub struct PackageSigner {
    signing_key: Vec<u8>,
}

impl PackageSigner {
    pub fn new(signing_key: impl Into<Vec<u8>>) -> Self {
        Self {
            signing_key: signing_key.into(),
        }
    }

    pub fn digest_artifact(bytes: &[u8]) -> String {
        let mut h = Sha256::new();
        h.update(bytes);
        hex_encode(&h.finalize())
    }

    pub fn sign_provenance(&self, provenance: BuildProvenance) -> Result<SignedProvenance, String> {
        let canonical = serde_json::to_string(&provenance).map_err(|e| e.to_string())?;
        let mut mac = HmacSha256::new_from_slice(&self.signing_key)
            .map_err(|e| format!("hmac error: {e}"))?;
        mac.update(canonical.as_bytes());
        let sig = hex_encode(&mac.finalize().into_bytes());
        Ok(SignedProvenance {
            provenance,
            signature_hex: sig,
        })
    }

    pub fn verify_provenance(&self, signed: &SignedProvenance, artifact_bytes: &[u8]) -> bool {
        let actual_digest = Self::digest_artifact(artifact_bytes);
        if !ct_eq(
            actual_digest.as_bytes(),
            signed.provenance.artifact_sha256.as_bytes(),
        ) {
            return false;
        }
        let Ok(canonical) = serde_json::to_string(&signed.provenance) else {
            return false;
        };
        let Ok(mut mac) = HmacSha256::new_from_slice(&self.signing_key) else {
            return false;
        };
        mac.update(canonical.as_bytes());
        let expected = hex_encode(&mac.finalize().into_bytes());
        ct_eq(expected.as_bytes(), signed.signature_hex.as_bytes())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AdvisorySeverity {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityAdvisory {
    pub id: String,
    pub package: String,
    pub affected_req: String,
    pub severity: AdvisorySeverity,
    pub title: String,
    pub patched_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditFinding {
    pub advisory_id: String,
    pub package: String,
    pub installed_version: String,
    pub severity: AdvisorySeverity,
    pub title: String,
    pub patched_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditReport {
    pub total_packages: usize,
    pub findings: Vec<AuditFinding>,
}

impl AuditReport {
    pub fn is_clean(&self) -> bool {
        self.findings.is_empty()
    }
}

/// Dependency Vulnerability Auditor matching `KoraLockfile` entries against known advisories.
pub struct SecurityAuditor {
    advisories: Vec<SecurityAdvisory>,
}

impl SecurityAuditor {
    pub fn new(advisories: Vec<SecurityAdvisory>) -> Self {
        Self { advisories }
    }

    pub fn audit_lockfile(&self, lock: &KoraLockfile) -> AuditReport {
        let mut findings = Vec::new();
        for pkg in &lock.package {
            let Ok(ver) = SemVer::parse(&pkg.version) else {
                continue;
            };
            for adv in &self.advisories {
                if adv.package == pkg.name && ver.matches_requirement(&adv.affected_req) {
                    findings.push(AuditFinding {
                        advisory_id: adv.id.clone(),
                        package: pkg.name.clone(),
                        installed_version: pkg.version.clone(),
                        severity: adv.severity,
                        title: adv.title.clone(),
                        patched_version: adv.patched_version.clone(),
                    });
                }
            }
        }
        AuditReport {
            total_packages: lock.package.len(),
            findings,
        }
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::LockedPackage;

    #[test]
    fn generates_sbom_verifies_provenance_audits_and_orders_workspace() {
        let lock = KoraLockfile {
            version: 1,
            package: vec![LockedPackage {
                name: "kora-http".into(),
                version: "1.2.0".into(),
                source: "registry+https://registry.kora-lang.org".into(),
                checksum: "abc123".into(),
                dependencies: BTreeMap::new(),
            }],
        };

        let sbom_json = generate_cyclonedx_sbom("payments-api", "1.0.0", &lock);
        assert!(sbom_json.contains("CycloneDX"));
        assert!(sbom_json.contains("pkg:kora/kora-http@1.2.0"));

        let signer = PackageSigner::new(b"release-signing-key-32bytes");
        let tarball = b"deterministic-kora-package-bytes";
        let prov = BuildProvenance {
            package_name: "kora-http".into(),
            version: "1.2.0".into(),
            artifact_sha256: PackageSigner::digest_artifact(tarball),
            source_commit: "deadbeef".into(),
            builder_id: "github-actions/kora-release".into(),
            reproducible: true,
        };
        let signed = signer.sign_provenance(prov).unwrap();
        assert!(signer.verify_provenance(&signed, tarball));
        assert!(!signer.verify_provenance(&signed, b"tampered-bytes"));

        let auditor = SecurityAuditor::new(vec![SecurityAdvisory {
            id: "KORA-SA-2026-001".into(),
            package: "kora-http".into(),
            affected_req: "<=1.2.5".into(),
            severity: AdvisorySeverity::High,
            title: "Header smuggling in legacy parser".into(),
            patched_version: "1.3.0".into(),
        }]);
        let report = auditor.audit_lockfile(&lock);
        assert!(!report.is_clean());
        assert_eq!(report.findings[0].advisory_id, "KORA-SA-2026-001");

        let order = WorkspaceResolver::resolve_build_order(&[
            WorkspaceMember {
                name: "app".into(),
                path: "services/app".into(),
                local_deps: vec!["shared".into()],
            },
            WorkspaceMember {
                name: "shared".into(),
                path: "libs/shared".into(),
                local_deps: vec![],
            },
        ])
        .unwrap();
        assert_eq!(order, vec!["shared", "app"]);
    }
}
