# nurl-channel
# follow channels and git sources, and generate the nurl fetcher files
# NOTE : at runtime, nurl calls `nix` : it must be in PATH.
{
  lib,
  craneLib,
  pkg-config,
  makeWrapper,
  nurl-src,
  nix,
  openssl,
  libgit2,
  zlib,
  ...
}:
let
  name = "nurl-channel";
  src = craneLib.cleanCargoSource ./nurl-channel;

  # use the flake input as the checkout of the nurl git dependency
  cargoVendorDir = craneLib.vendorCargoDeps {
    inherit src;
    overrideVendorGitCheckout =
      ps: drv:
      if lib.any (p: lib.hasPrefix "git+https://github.com/MadMcCrow/nurl" p.source) ps then
        drv.overrideAttrs (_: {
          src = nurl-src;
        })
      else
        drv;
  };

  commonArgs = {
    pname = name;
    version = "0.1.0";
    inherit src cargoVendorDir;
    strictDeps = true;
    nativeBuildInputs = [
      pkg-config
      makeWrapper
    ];
    buildInputs = [
      openssl
      libgit2
      zlib
    ];
    # try to build without location details (stack trace) for smaller binary
    # RUSTFLAGS = "-ZLocation-detail=none";
    # Only supported by nightly rust, and it would require extra packaging work
  };
in
craneLib.buildPackage (
  commonArgs
  // {
    cargoArtifacts = craneLib.buildDepsOnly commonArgs;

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
)
