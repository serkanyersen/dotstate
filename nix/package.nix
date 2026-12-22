{
  lib,
  rustPlatform,
  cmake,
  git,
  perl,
  openssl,
  pkg-config,
}:
let
  inherit (builtins) readFile;
  cargoToml = builtins.fromTOML (readFile ../Cargo.toml);
  version = cargoToml.package.version;
in
rustPlatform.buildRustPackage {
  pname = "dotstate";
  inherit version;

  src = lib.cleanSource ../.;

  cargoLock = {
    lockFile = ../Cargo.lock;
  };

  # The nixpkgs cargo hook asks these crates to link system libraries. DotState
  # needs libgit2 with experimental SHA-256 support, which nixpkgs does not
  # package. Build the bundled copies instead, like the release binaries.
  preBuild = ''
    unset LIBGIT2_NO_VENDOR RUSTONIG_SYSTEM_LIBONIG AWS_LC_SYS_USE_SYSTEM
  '';

  doCheck = true;

  nativeBuildInputs = [
    cmake
    git
    perl
    pkg-config
  ];

  buildInputs = [
    openssl
  ];

  meta = with lib; {
    description = "A modern, secure, and user-friendly dotfile manager built with Rust";
    homepage = "https://dotstate.serkan.dev";
    license = licenses.mit;
    maintainers = with maintainers; [ ];
    platforms = platforms.linux ++ platforms.darwin;
    mainProgram = "dotstate";
    sourceProvenance = with sourceTypes; [ fromSource ];
  };
}
