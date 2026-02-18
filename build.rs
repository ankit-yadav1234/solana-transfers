/// build.rs — runs automatically before compiling your Rust code.
/// It reads the .proto file and generates Rust structs from it.
/// The generated file lands in OUT_DIR and is included via pb/mod.rs.
fn main() {
    prost_build::compile_protos(
        &["proto/transfer.proto"],   // input .proto files
        &["proto/"],                 // import search paths
    )
    .expect("Failed to compile protobuf definitions");
}
