load('ext://helm_resource', 'helm_resource', 'helm_repo')
load('ext://dotenv', 'dotenv')
dotenv()

helm_repo('open-telemetry', 'https://open-telemetry.github.io/opentelemetry-helm-charts')
helm_repo('grafana-community', 'https://grafana-community.github.io/helm-charts')
helm_repo('prometheus-community', 'https://prometheus-community.github.io/helm-charts')

docker_build(
    'backend-server',
    context="crates",
    dockerfile='./deploy/backend-server/build/Dockerfile',
    only=[
        'backend-server',
        'common',
        'protos',
    ],
)

docker_build(
    'gateway-server',
    context="crates",
    dockerfile='./deploy/gateway-server/build/Dockerfile',
    only=[
        'gateway-server',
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
    labels=['observability']
)

helm_resource(
    'grafana',
    'grafana-community/grafana',
    resource_deps=['grafana-community'],
    flags=['--values=helm/grafana-values.yaml'],
    port_forwards=['3000'],
    labels=['observability']
)

helm_resource(
    name='loki',
    chart='grafana-community/loki',
    resource_deps=['grafana-community'],
    flags=[
        '--values=helm/loki-values.yaml',
    ],
    labels=['observability']
)

helm_resource(
    name='tempo',
    chart='grafana-community/tempo',
    resource_deps=['grafana-community'],
    labels=['observability']
)

helm_resource(
    'prometheus',
    chart='prometheus-community/prometheus',
    resource_deps=['prometheus-community'],
    flags=['--values=helm/prometheus-values.yaml'],
    labels=['observability']
)

k8s_yaml(blob(str(read_file('deploy/secret.yaml'))
    .replace('__ALIBABA_ACCESS_KEY_ID__', os.getenv("ALIBABA_ACCESS_KEY_ID"))
    .replace('__ALIBABA_ACCESS_KEY_SECRET__', os.getenv("ALIBABA_ACCESS_KEY_SECRET"))
))
k8s_yaml([
    'deploy/backend-server/dev/backend-server.yaml',
    'deploy/gateway-server/dev/gateway-server.yaml',
])

k8s_resource(
    'gateway-server',
    port_forwards = ['50051']
)
