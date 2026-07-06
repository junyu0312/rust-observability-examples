fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_prost_build::configure()
        .protoc_arg("--experimental_allow_proto3_optional")
        .build_server(true)
        .compile_protos(&["protos/rpc.proto", "protos/event.proto"], &["protos"])?;

    Ok(())
}
