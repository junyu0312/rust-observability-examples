use std::sync::OnceLock;
use std::time::Duration;

use opentelemetry::global;
use opentelemetry::trace::TracerProvider;
use opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge;
use opentelemetry_otlp::ExporterBuildError;
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::logs::SdkLoggerProvider;
use opentelemetry_sdk::metrics::PeriodicReader;
use opentelemetry_sdk::metrics::SdkMeterProvider;
use opentelemetry_sdk::trace::SdkTracerProvider;
use tracing::error;
use tracing_opentelemetry::MetricsLayer;
use tracing_opentelemetry::OpenTelemetryLayer;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::Layer;
use tracing_subscriber::fmt;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

fn get_resource(service_name: String) -> Resource {
    static RESOURCE: OnceLock<Resource> = OnceLock::new();
    RESOURCE
        .get_or_init(|| Resource::builder().with_service_name(service_name).build())
        .clone()
}

pub struct OtelGuard {
    tracer_provider: SdkTracerProvider,
    meter_provider: SdkMeterProvider,
}

impl Drop for OtelGuard {
    fn drop(&mut self) {
        if let Err(err) = self.tracer_provider.shutdown() {
            error!(?err, "Failed to shut down tracer provider");
        }
        if let Err(err) = self.meter_provider.shutdown() {
            error!(?err, "Failed to shut down meter provider");
        }
    }
}

fn init_std_logger() -> impl Layer<tracing_subscriber::Registry> {
    fmt::layer()
        .with_target(true)
        .with_file(true)
        .with_line_number(true)
        .with_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
}

fn init_logger_provider(
    endpoint: &str,
    service_name: &str,
) -> Result<impl Layer<tracing_subscriber::Registry>, ExporterBuildError> {
    let exporter = opentelemetry_otlp::LogExporter::builder()
        .with_tonic()
        .with_endpoint(endpoint)
        .build()?;

    let logger_provider = SdkLoggerProvider::builder()
        .with_resource(get_resource(service_name.to_string()))
        .with_batch_exporter(exporter)
        .build();

    let otel_bridge = OpenTelemetryTracingBridge::new(&logger_provider);
    Ok(otel_bridge
        .with_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"))))
}

fn init_tracer_provider(
    endpoint: &str,
    service_name: &str,
) -> Result<SdkTracerProvider, ExporterBuildError> {
    let exporter = opentelemetry_otlp::SpanExporter::builder()
        .with_tonic()
        .with_endpoint(endpoint)
        .build()?;

    let tracer_provider = SdkTracerProvider::builder()
        .with_resource(get_resource(service_name.to_string()))
        .with_batch_exporter(exporter)
        .build();

    global::set_tracer_provider(tracer_provider.clone());

    Ok(tracer_provider)
}

fn init_meter_provider(
    endpoint: &str,
    service_name: &str,
) -> Result<SdkMeterProvider, ExporterBuildError> {
    let exporter = opentelemetry_otlp::MetricExporter::builder()
        .with_tonic()
        .with_endpoint(endpoint)
        .build()?;

    let reader = PeriodicReader::builder(exporter)
        .with_interval(Duration::from_secs(30))
        .build();

    // let stdout_reader =
    // PeriodicReader::builder(opentelemetry_stdout::MetricExporter::default()).build();

    let meter_provider = SdkMeterProvider::builder()
        .with_resource(get_resource(service_name.to_string()))
        .with_reader(reader)
        // .with_reader(stdout_reader)
        .build();

    global::set_meter_provider(meter_provider.clone());

    Ok(meter_provider)
}

// `https://github.com/tokio-rs/tracing-opentelemetry/blob/v0.1.x/examples/opentelemetry-otlp.rs`
pub fn init_monitoring(endpoint: &str, service_name: String) -> anyhow::Result<OtelGuard> {
    let std_logger = init_std_logger();
    let logger_provider = init_logger_provider(endpoint, &service_name)?;
    let tracer_provider = init_tracer_provider(endpoint, &service_name)?;
    let meter_provider = init_meter_provider(endpoint, &service_name)?;

    let tracer = tracer_provider.tracer(service_name);

    tracing_subscriber::registry()
        .with(std_logger.and_then(logger_provider))
        .with(MetricsLayer::new(meter_provider.clone()))
        .with(OpenTelemetryLayer::new(tracer))
        .init();

    Ok(OtelGuard {
        tracer_provider,
        meter_provider,
    })
}
