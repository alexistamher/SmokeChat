fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = "../../../proto";
    println!("cargo:rerun-if-changed={root}");
    // content.proto queda fuera a propósito: el server no interpreta los mensajes.
    let files = protox::compile(["smokechat/v1/frames.proto", "smokechat/v1/http.proto"], [root])?;
    prost_build::Config::new()
        // Su `Debug` está en proto.rs y no muestra el contenido ni los secretos.
        .skip_debug([
            ".smokechat.v1.Envelope",
            ".smokechat.v1.RegisterRequest",
            ".smokechat.v1.LoginRequest",
            ".smokechat.v1.SessionCreated",
            ".smokechat.v1.ChangePasswordRequest",
        ])
        .compile_fds(files)?;
    Ok(())
}
