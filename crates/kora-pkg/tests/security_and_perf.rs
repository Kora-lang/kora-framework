//! Supply-Chain Security (Tampered Provenance, Circular Workspaces, Vulnerability Audit) & Perf Tests for `kora-pkg`.

use kora_pkg::{
    AdvisorySeverity, BuildProvenance, KoraLockfile, LockedPackage, PackageSigner,
    SecurityAdvisory, SecurityAuditor, SemVer, WorkspaceMember, WorkspaceResolver,
    generate_cyclonedx_sbom,
};
use std::collections::BTreeMap;
use std::time::Instant;

#[test]
fn security_rejects_tampered_artifacts_wrong_keys_and_workspace_cycles() {
    let signer = PackageSigner::new(b"official-release-key");
    let rogue = PackageSigner::new(b"attacker-forged-key");
    let artifact = b"verified-package-tarball-v1.0.0";

    let prov = BuildProvenance {
        package_name: "kora-auth".into(),
        version: "1.0.0".into(),
        artifact_sha256: PackageSigner::digest_artifact(artifact),
        source_commit: "a1b2c3d4".into(),
        builder_id: "kora-ci".into(),
        reproducible: true,
    };
    let signed = signer.sign_provenance(prov).unwrap();
    assert!(signer.verify_provenance(&signed, artifact));
    assert!(!rogue.verify_provenance(&signed, artifact));
    assert!(!signer.verify_provenance(&signed, b"trojan-injected-bytes"));

    // Circular workspace graph must fail cleanly
    let cycle = WorkspaceResolver::resolve_build_order(&[
        WorkspaceMember {
            name: "a".into(),
            path: "a".into(),
            local_deps: vec!["b".into()],
        },
        WorkspaceMember {
            name: "b".into(),
            path: "b".into(),
            local_deps: vec!["a".into()],
        },
    ]);
    assert!(cycle.is_err());
}

#[test]
fn perf_audits_and_generates_sbom_for_500_locked_packages() {
    let mut pkgs = Vec::with_capacity(500);
    for i in 0..500 {
        pkgs.push(LockedPackage {
            name: format!("pkg-{i}"),
            version: format!("1.{}.0", i % 20),
            source: "registry+https://registry.kora-lang.org".into(),
            checksum: format!("{i:064x}"),
            dependencies: BTreeMap::new(),
        });
    }
    let lock = KoraLockfile {
        version: 1,
        package: pkgs,
    };
    let auditor = SecurityAuditor::new(vec![SecurityAdvisory {
        id: "KORA-ADV-999".into(),
        package: "pkg-42".into(),
        affected_req: "^1.2.0".into(),
        severity: AdvisorySeverity::Critical,
        title: "Critical deserialization bug".into(),
        patched_version: "2.0.0".into(),
    }]);

    let t0 = Instant::now();
    let sbom = generate_cyclonedx_sbom("enterprise-app", "3.0.0", &lock);
    let report = auditor.audit_lockfile(&lock);
    assert!(sbom.contains("CycloneDX"));
    assert_eq!(report.total_packages, 500);
    assert_eq!(report.findings.len(), 1);
    assert!(
        SemVer::parse("1.2.0")
            .unwrap()
            .matches_requirement("^1.2.0")
    );
    assert!(
        t0.elapsed().as_millis() < 1500,
        "SBOM + Audit latency regression: {:?}",
        t0.elapsed()
    );
}
