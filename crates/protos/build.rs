fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_prost_build::compile_protos("proto/dbwriter.proto")?;
    tonic_prost_build::compile_protos("proto/dbreader.proto")?;
    Ok(())
}
