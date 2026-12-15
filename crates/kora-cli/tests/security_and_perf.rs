//! CLI Security (Hardened Non-Root Docker/K8s Output, Invalid Target Rejection) & Live Bench Tests for `kora-cli`.

use std::process::Command;

#[test]
fn security_deploy_generates_non_root_docker_and_hardened_k8s_and_rejects_unknown_targets() {
    let bin = env!("CARGO_BIN_EXE_kora");

    let docker_out = Command::new(bin)
        .args(["deploy", "docker", "payments-api"])
        .output()
        .expect("run kora deploy docker");
    assert!(docker_out.status.success());
    let df = String::from_utf8_lossy(&docker_out.stdout);
    assert!(df.contains("USER kora"));
    assert!(df.contains("/health/live"));

    let k8s_out = Command::new(bin)
        .args(["deploy", "k8s", "payments-api"])
        .output()
        .expect("run kora deploy k8s");
    assert!(k8s_out.status.success());
    let yaml = String::from_utf8_lossy(&k8s_out.stdout);
    assert!(yaml.contains("runAsNonRoot: true"));
    assert!(yaml.contains("allowPrivilegeEscalation: false"));
    assert!(yaml.contains("readOnlyRootFilesystem: true"));

    let bad = Command::new(bin)
        .args(["deploy", "invalid_target"])
        .output()
        .expect("run kora deploy invalid");
    assert!(!bad.status.success());
}

#[test]
fn perf_cli_bench_executes_real_measurements() {
    let bin = env!("CARGO_BIN_EXE_kora");
    let out = Command::new(bin)
        .arg("bench")
        .output()
        .expect("run kora bench");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("lexer (sample module)"));
    assert!(stdout.contains("parser (sample module)"));
    assert!(stdout.contains("Ops/sec"));
}
