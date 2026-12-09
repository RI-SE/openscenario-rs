{
  description = "Rust library for parsing and manipulating OpenSCENARIO files";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      inherit (nixpkgs) lib;
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];
      forAllSystems = f: lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
      cargoToml = lib.importTOML ./Cargo.toml;
    in
    {
      packages = forAllSystems (pkgs: {
        default = self.packages.${pkgs.stdenv.hostPlatform.system}.openscenario-rs;

        # The `openscenario-cli` binary. The check phase also tests the library.
        openscenario-rs = pkgs.rustPlatform.buildRustPackage {
          pname = cargoToml.package.name;
          inherit (cargoToml.package) version;
          src = lib.cleanSource ./.;
          cargoLock.lockFile = ./Cargo.lock;

          # `validation` links system libxml2 through the `libxml` crate, whose
          # build.rs finds it with pkg-config and generates bindings with bindgen.
          nativeBuildInputs = [
            pkgs.pkg-config
            pkgs.rustPlatform.bindgenHook
          ];
          buildInputs = [ pkgs.libxml2 ];

          # Build only the CLI workspace member. It enables the `analysis` and
          # `validation` features of the library itself, so no buildFeatures.
          cargoBuildFlags = [
            "--package"
            "openscenario-cli"
          ];

          # Test the library with all its features and the CLI. The package
          # prefix is needed because `cli/` has none of these features.
          cargoTestFlags = [
            "--package"
            "openscenario-rs"
            "--package"
            "openscenario-cli"
          ];
          checkFeatures = [
            "openscenario-rs/analysis"
            "openscenario-rs/builder"
            "openscenario-rs/validation"
          ];
          # These read conformance/corpus/, which scripts/fetch-corpus.sh clones
          # over the network; the build sandbox has neither the corpus nor network.
          checkFlags = [
            "--skip=catalog_file_and_the_root_agree_on_every_catalog_branch_corpus_file"
            "--skip=a_catalog_document_from_the_corpus_parses_through_the_root"
          ];

          meta = {
            inherit (cargoToml.package) description homepage;
            license = lib.licenses.gpl3Only;
            mainProgram = "openscenario-cli";
          };
        };
      });

      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          inputsFrom = [ self.packages.${pkgs.stdenv.hostPlatform.system}.openscenario-rs ];
          packages = [
            pkgs.clippy
            pkgs.rustfmt
            pkgs.rust-analyzer
            pkgs.git
          ];
          RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
        };
      });

      checks = forAllSystems (pkgs: {
        package = self.packages.${pkgs.stdenv.hostPlatform.system}.openscenario-rs;
      });

      formatter = forAllSystems (pkgs: pkgs.nixfmt);
    };
}
