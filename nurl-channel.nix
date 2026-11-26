# nurl-channel
# follow channels and git sources, and generate the nurl fetcher files
# NOTE : at runtime, nurl calls `nix` : it must be in PATH.
{
  lib,
  rustPlatform,
  pkg-config,
  makeWrapper,
  nurl-lib,
  nix,
  openssl,
  libgit2,
  zlib,
  ...
}:
let
  name = "nurl-channel";
  src  = ./nurl-channel;
in
rustPlatform.buildRustPackage {
  pname = name;
  version = "0.1.0";
  inherit src;
  cargoLock = {
    lockFile = src + "/Cargo.lock";
    # allowBuiltinFetchGit = true;
  };
  # deps :
  nativeBuildInputs = [
    pkg-config
    makeWrapper
  ];
  buildInputs = [
    nurl-lib
    openssl
    libgit2
    zlib
    nix
  ];

  postInstall = ''
      wrapProgram $out/bin/${name} \
        --prefix PATH : ${lib.makeBinPath [ nix ]}
    '';

  meta = {
    description = "Follow channels and git sources, and generate nurl fetcher files";
    mainProgram = "nurl-channel";
    license = lib.licenses.mit;
    platforms = lib.platforms.unix;
  };
}
