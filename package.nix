{
  lib,
  pkg-config,
  rustPlatform,
  glib,
  gmime3,
  pcre2,
}:

let
  cargoToml = builtins.fromTOML (builtins.readFile ./Cargo.toml);
in
rustPlatform.buildRustPackage {
  pname = cargoToml.package.name;
  version = cargoToml.package.version;

  src = builtins.path {
    path = ./.;
    name = "source";
    filter = path: type: baseNameOf path != ".git" && baseNameOf path != "target";
  };

  cargoLock.lockFile = ./Cargo.lock;

  nativeBuildInputs = [
    pkg-config
    rustPlatform.bindgenHook
  ];
  buildInputs = [
    glib
    gmime3
    pcre2
  ];

  meta = {
    license = lib.licenses.gpl3Only;
    mainProgram = cargoToml.package.name;
  };
}
