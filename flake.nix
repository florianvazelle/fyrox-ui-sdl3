{


  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    crane.url = "github:ipetkov/crane";
    utils.url = "github:numtide/flake-utils";

    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, fenix, utils, crane, nixpkgs }:
    utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs { inherit system; };

        toolchain = with fenix.packages.${system}; fromToolchainFile {
          file = ./rust-toolchain.toml;
          sha256 = "sha256-+9FmLhAOezBZCOziO0Qct1NOrfpjNsXxc/8I0c7BdKE=";
        };

        craneLib = (crane.mkLib pkgs).overrideToolchain (p: toolchain);
        src = craneLib.cleanCargoSource ./.;

      in {
        defaultPackage = with pkgs; craneLib.buildPackage {
          src = ./.;
          nativeBuildInputs = [
            # sdl3
            sdl3

            # shaderc
            cmake libcxx git python3
          ];
          preBuild = ''
            export LD_LIBRARY_PATH=${lib.makeLibraryPath [ sdl3 stdenv.cc.cc ]}:$LD_LIBRARY_PATH
          '';
        };

        devShell = with pkgs; mkShell {
          buildInputs = [
            # rust
            toolchain
            
            # sdl3
            sdl3
            
            # shaderc (link the prebuilt library instead of building it from source)
            shaderc

            # tools
            mdbook just typos taplo
            llvmPackages_21.clang-tools # clang-format
          ];
          LD_LIBRARY_PATH = "${lib.makeLibraryPath [ sdl3 shaderc stdenv.cc.cc ]}";
          SHADERC_LIB_DIR = "${lib.getLib shaderc}/lib";
          RUST_SRC_PATH = rustPlatform.rustLibSrc;
          RUSTFLAGS = "-Awarnings";
        };
      }
    );
}
