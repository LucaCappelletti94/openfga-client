//! Generates the `openfga.v1` code of this workspace from the protos in `codegen/proto`.
//!
//! `cargo run -p codegen` rewrites the generated files, and `cargo run -p codegen -- --check`
//! fails when a checked-in file differs from a fresh one. `just update` refreshes
//! `codegen/proto` from [openfga/api](https://github.com/openfga/api) before generating.
//!
//! * `openfga-client-types/src/gen` receives the messages (`prost-build`), their JSON encoding
//!   (`pbjson-build`) and the encoded `FileDescriptorSet` of the `openfga.v1` files.
//! * `src/gen` receives the tonic client, which refers to the messages in `openfga-client-types`.

use std::{
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

use anyhow::{Context, bail};
use prost::Message;
use prost_build::{Config, Module};
use prost_reflect::{DynamicMessage, MessageDescriptor};
use prost_types::FileDescriptorProto;

const PACKAGE: &str = "openfga.v1";

const TYPES_CRATE: &str = "::openfga_client_types";

/// Rust types for the well-known types `openfga.v1` uses, as `(proto path, rust path)`.
///
/// `prost-wkt-types` gives them OpenFGA's JSON encoding without `std`.
const WELL_KNOWN_TYPES: [(&str, &str); 6] = [
    (".google.protobuf.Timestamp", "::prost_wkt_types::Timestamp"),
    (".google.protobuf.Struct", "::prost_wkt_types::Struct"),
    (".google.protobuf.Value", "::prost_wkt_types::Value"),
    (".google.protobuf.ListValue", "::prost_wkt_types::ListValue"),
    (".google.protobuf.Int32Value", "i32"),
    (".google.protobuf.Any", "::prost_wkt_types::Any"),
];

/// What a run does with the freshly generated files.
enum Mode {
    /// Writes them over the checked-in ones.
    Write,
    /// Fails when a checked-in file differs from a fresh one.
    Check,
}

/// A generated file, at its path relative to the workspace.
struct GeneratedFile {
    path: PathBuf,
    contents: Vec<u8>,
    /// Set for an encoded `FileDescriptorSet`, which is compared as decoded messages because
    /// `prost-reflect` encodes the map fields of custom options in a random order.
    descriptor_set: Option<MessageDescriptor>,
}

impl GeneratedFile {
    fn source(path: PathBuf, contents: String) -> Self {
        Self {
            path,
            contents: contents.into_bytes(),
            descriptor_set: None,
        }
    }

    /// Returns whether `existing` holds what this file holds.
    fn matches(&self, existing: &[u8]) -> bool {
        match &self.descriptor_set {
            None => existing == self.contents,
            Some(descriptor) => {
                match (
                    DynamicMessage::decode(descriptor.clone(), existing),
                    DynamicMessage::decode(descriptor.clone(), self.contents.as_slice()),
                ) {
                    (Ok(existing), Ok(fresh)) => existing == fresh,
                    _ => false,
                }
            }
        }
    }
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let mode = match arguments.as_slice() {
        [] => Mode::Write,
        [flag] if flag == "--check" => Mode::Check,
        _ => {
            eprintln!("usage: codegen [--check]");
            return ExitCode::FAILURE;
        }
    };
    match run(&mode) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("codegen: {error:#}");
            ExitCode::FAILURE
        }
    }
}

/// Generates every file and writes or checks it according to `mode`.
///
/// A checked-in file that matches its fresh version is left untouched.
fn run(mode: &Mode) -> anyhow::Result<()> {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .context("codegen has no parent directory")?;
    let files = generate(&workspace.join("codegen/proto"))?;
    let mut stale = Vec::new();
    for file in &files {
        let path = workspace.join(&file.path);
        if fs::read(&path).is_ok_and(|existing| file.matches(&existing)) {
            continue;
        }
        match mode {
            Mode::Write => {
                if let Some(directory) = path.parent() {
                    fs::create_dir_all(directory)
                        .with_context(|| format!("creating {}", directory.display()))?;
                }
                fs::write(&path, &file.contents)
                    .with_context(|| format!("writing {}", path.display()))?;
            }
            Mode::Check => stale.push(path.display().to_string()),
        }
    }
    if !stale.is_empty() {
        bail!("stale, rerun `cargo run -p codegen`: {}", stale.join(", "));
    }
    Ok(())
}

/// Returns every generated file.
fn generate(proto_root: &Path) -> anyhow::Result<Vec<GeneratedFile>> {
    let mut compiler = compile(proto_root)?;
    let compiled = compiler.include_imports(true).file_descriptor_set();
    let descriptor_set = compiler
        .descriptor_pool()
        .get_message_by_name("google.protobuf.FileDescriptorSet")
        .context("the compiled protos lack google.protobuf.FileDescriptorSet")?;
    // `encode_file_descriptor_set` keeps the custom options (`validate`, `openapiv2`, `google.api`),
    // which `prost_types` drops on decoding.
    let package_descriptors = compiler.include_imports(false).encode_file_descriptor_set();
    let types_dir = PathBuf::from("openfga-client-types/src/gen");

    let mut types_config = Config::new();
    configure_messages(&mut types_config);
    let types = generate_package(&mut types_config, &compiled.file)?;

    let mut pbjson = pbjson_build::Builder::new();
    pbjson
        .register_descriptors(&compiled.encode_to_vec())?
        .btree_map(["."]);
    let mut serde = String::from("// This file is @generated by pbjson-build.\n");
    for (_, writer) in pbjson.generate(&[format!(".{PACKAGE}")], |_| Ok(Vec::new()))? {
        serde.push_str(&String::from_utf8(writer)?);
    }

    let mut client_config = Config::new();
    configure_messages(&mut client_config);
    client_config
        .extern_path(format!(".{PACKAGE}"), TYPES_CRATE)
        .service_generator(
            tonic_prost_build::configure()
                .build_server(false)
                .compile_well_known_types(true)
                .service_generator(),
        );
    let client = generate_package(&mut client_config, &compiled.file)?;

    Ok(vec![
        GeneratedFile::source(types_dir.join(format!("{PACKAGE}.rs")), types),
        GeneratedFile::source(types_dir.join(format!("{PACKAGE}.serde.rs")), serde),
        GeneratedFile {
            path: types_dir.join(format!("{PACKAGE}.bin")),
            contents: package_descriptors,
            descriptor_set: Some(descriptor_set),
        },
        GeneratedFile::source(PathBuf::from(format!("src/gen/{PACKAGE}.tonic.rs")), client),
    ])
}

/// Opens every proto of [`PACKAGE`], keeping its comments.
fn compile(proto_root: &Path) -> anyhow::Result<protox::Compiler> {
    let package_dir = proto_root.join(PACKAGE.replace('.', "/"));
    let mut proto_names = Vec::new();
    for entry in
        fs::read_dir(&package_dir).with_context(|| format!("reading {}", package_dir.display()))?
    {
        let path = entry?.path();
        if path
            .extension()
            .is_some_and(|extension| extension == "proto")
        {
            proto_names.push(path.strip_prefix(proto_root)?.to_path_buf());
        }
    }
    proto_names.sort();

    let mut compiler = protox::Compiler::new([proto_root])?;
    compiler.include_source_info(true);
    for proto_name in &proto_names {
        compiler.open_file(proto_name)?;
    }
    Ok(compiler)
}

/// Applies the message options shared by the types crate and the client.
fn configure_messages(config: &mut Config) {
    config
        .btree_map(["."])
        .bytes(["."])
        .compile_well_known_types();
    for (proto_path, rust_path) in WELL_KNOWN_TYPES {
        config.extern_path(proto_path, rust_path);
    }
}

/// Runs `prost-build` on `files` and returns the code of [`PACKAGE`].
fn generate_package(config: &mut Config, files: &[FileDescriptorProto]) -> anyhow::Result<String> {
    let requests = files
        .iter()
        .map(|file| {
            (
                Module::from_protobuf_package_name(file.package()),
                file.clone(),
            )
        })
        .collect();
    config
        .generate(requests)?
        .remove(&Module::from_protobuf_package_name(PACKAGE))
        .with_context(|| format!("prost-build produced no module for {PACKAGE}"))
}
