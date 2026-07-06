load('ext://helm_resource', 'helm_resource', 'helm_repo')

helm_repo('open-telemetry', 'https://open-telemetry.github.io/opentelemetry-helm-charts')
helm_repo('grafana-community', 'https://grafana-community.github.io/helm-charts')
helm_repo('prometheus-community', 'https://prometheus-community.github.io/helm-charts')

docker_build(
    'server',
    context="crates",
    dockerfile='./deploy/server/build/Dockerfile',
    only=[
        'server',
        'common',
        'protos',
    ],
)

# Censor server: build from predict directory (standalone crate with path deps)
docker_build(
    'client',
    context="crates",
    dockerfile='./deploy/client/build/Dockerfile',
    only=[
        'client',
        'common',
        'protos',
    ],
)

helm_resource(
    'opentelemetry-collector',
    'open-telemetry/opentelemetry-collector',
    resource_deps=['open-telemetry'],
    flags=[
        '--values=helm/otel-values.yaml',
    ],
    labels=['observerbility']
)

helm_resource(
    'grafana',
    'grafana-community/grafana',
    resource_deps=['grafana-community'],
    flags=['--values=helm/grafana-values.yaml'],
    port_forwards=['3000'],
    labels=['observerbility']
)

helm_resource(
    name='loki',
    chart='grafana-community/loki',
    resource_deps=['grafana-community'],
    flags=[
        '--values=helm/loki-values.yaml',
    ],
    labels=['observerbility']
)

helm_resource(
    name='tempo',
    chart='grafana-community/tempo',
    resource_deps=['grafana-community'],
    labels=['observerbility']
)

helm_resource(
    'prometheus',
    chart='prometheus-community/prometheus',
    resource_deps=['prometheus-community'],
    flags=['--values=helm/prometheus-values.yaml'],
    labels=['observerbility']
)

k8s_yaml([
    'deploy/server/dev/server.yaml',
    'deploy/client/dev/client.yaml'
])
