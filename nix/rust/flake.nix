# The Rust toolchain of the workspace, which devbox installs from this flake.
#
# The release builds of the Rust project, repackaged by rust-overlay: Nix's
# own rustc carries the standard library of the build machine only, and a
# standard library built by the Rust project is refused by it (E0514,
# "compiled by an incompatible version of rustc"). This toolchain carries
# the standard library of the two phone targets that `task contract:cross`
# builds for. Each archive is fetched by its SHA-256, which rust-overlay
# holds for each release; `flake.lock` pins both inputs by revision and
# hash, and nixpkgs is the revision devbox resolves for the other packages.
{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/1e69be93f90631933f1b6cb823bc985c152d2575";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    { nixpkgs, rust-overlay, ... }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];
      toolchain =
        system:
        let
          pkgs = import nixpkgs {
            inherit system;
            overlays = [ rust-overlay.overlays.default ];
          };
        in
        pkgs.rust-bin.stable."1.99.1".minimal.override {
          extensions = [
            "clippy"
            "rustfmt"
          ];
          targets = [
            "aarch64-linux-android"
            "aarch64-apple-ios"
          ];
        };
    in
    {
      packages = nixpkgs.lib.genAttrs systems (system: {
        rust = toolchain system;
      });
    };
}
