//! Cloud-Native Deployment Artifact Generators for Kora (`Dockerfile`, Kubernetes Deployment/Service/HPA).

/// Generates a hardened multi-stage non-root production Dockerfile with built-in `/health/live` check.
pub fn generate_hardened_dockerfile(app_name: &str, port: u16) -> String {
    format!(
        r#"# Multi-stage hardened Kora production image
FROM rust:1.86-slim AS builder
WORKDIR /app
COPY . .
RUN kora build src/main.kora

FROM debian:bookworm-slim AS runtime
RUN groupadd -r kora && useradd -r -g kora kora
WORKDIR /srv/{app_name}
COPY --from=builder /app/.kora-build/target/release/{app_name} /usr/local/bin/{app_name}
USER kora
EXPOSE {port}
ENV PORT={port}
HEALTHCHECK --interval=15s --timeout=3s --retries=3 CMD ["/bin/sh", "-c", "exec 3<>/dev/tcp/127.0.0.1/{port} && printf 'GET /health/live HTTP/1.1\r\nHost: localhost\r\n\r\n' >&3 && grep -q 200 <&3"]
ENTRYPOINT ["/usr/local/bin/{app_name}"]
"#
    )
}

/// Generates Kubernetes Deployment (non-root, readOnlyRootFilesystem, probes), Service, and HPA YAML.
pub fn generate_kubernetes_manifests(
    app_name: &str,
    image: &str,
    port: u16,
    replicas: u32,
) -> String {
    format!(
        r#"apiVersion: apps/v1
kind: Deployment
metadata:
  name: {app_name}
  labels:
    app.kubernetes.io/name: {app_name}
    app.kubernetes.io/managed-by: kora
spec:
  replicas: {replicas}
  selector:
    matchLabels:
      app: {app_name}
  template:
    metadata:
      labels:
        app: {app_name}
    spec:
      securityContext:
        runAsNonRoot: true
        runAsUser: 10001
        seccompProfile:
          type: RuntimeDefault
      containers:
        - name: {app_name}
          image: {image}
          ports:
            - containerPort: {port}
          securityContext:
            allowPrivilegeEscalation: false
            readOnlyRootFilesystem: true
            capabilities:
              drop: ["ALL"]
          livenessProbe:
            httpGet:
              path: /health/live
              port: {port}
            initialDelaySeconds: 5
            periodSeconds: 10
          readinessProbe:
            httpGet:
              path: /health/ready
              port: {port}
            initialDelaySeconds: 3
            periodSeconds: 5
          resources:
            requests:
              cpu: "100m"
              memory: "64Mi"
            limits:
              cpu: "500m"
              memory: "256Mi"
---
apiVersion: v1
kind: Service
metadata:
  name: {app_name}
spec:
  selector:
    app: {app_name}
  ports:
    - protocol: TCP
      port: 80
      targetPort: {port}
---
apiVersion: autoscaling/v2
kind: HorizontalPodAutoscaler
metadata:
  name: {app_name}-hpa
spec:
  scaleTargetRef:
    apiVersion: apps/v1
    kind: Deployment
    name: {app_name}
  minReplicas: {replicas}
  maxReplicas: 10
  metrics:
    - type: Resource
      resource:
        name: cpu
        target:
          type: Utilization
          averageUtilization: 70
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_hardened_dockerfile_and_kubernetes_manifests() {
        let df = generate_hardened_dockerfile("orders-api", 8080);
        assert!(df.contains("USER kora"));
        assert!(df.contains("/health/live"));

        let k8s =
            generate_kubernetes_manifests("orders-api", "ghcr.io/kora-lang/orders:1.0", 8080, 3);
        assert!(k8s.contains("runAsNonRoot: true"));
        assert!(k8s.contains("readOnlyRootFilesystem: true"));
        assert!(k8s.contains("kind: HorizontalPodAutoscaler"));
    }
}
