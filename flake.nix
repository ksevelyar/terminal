{
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-26.11";
  };

  outputs = {
    nixpkgs,
    flake-utils,
    ...
  }:
    flake-utils.lib.eachDefaultSystem (
      system: let
        pkgs = import nixpkgs {inherit system;};
      in
        with pkgs; {
          devShells.default = mkShell {
            buildInputs = [
              alsa-lib
              vulkan-loader
              vulkan-tools
              mesa
              libGL
              libudev-zero
              wayland
              libxkbcommon

              pkg-config
              cargo-watch
              rust-analyzer
              cargo
              rustc
              rustfmt
              clippy

              jq
              python3

              (writeShellScriptBin "ci" ''
                set -euo pipefail
                cargo fmt --all -- --check --color always
                cargo clippy --all-features --workspace -- -D warnings
                cargo test
              '')
            ];

            CARGO_BUILD_JOBS = 12;
            RUST_TEST_THREADS = 12;
            LD_LIBRARY_PATH = lib.makeLibraryPath [
              alsa-lib
              vulkan-loader
              libudev-zero
              wayland
              libxkbcommon
              mesa
              libGL
            ];
          };

          devShells.ci-vulkan = mkShell {
            buildInputs = [alsa-lib vulkan-loader libudev-zero wayland libxkbcommon mesa libGL pkg-config];

            WGPU_BACKEND = "vulkan";
            VK_DRIVER_FILES = "${mesa}/share/vulkan/icd.d/lvp_icd.x86_64.json";
            LD_LIBRARY_PATH = lib.makeLibraryPath [
              alsa-lib
              vulkan-loader
              libudev-zero
              wayland
              libxkbcommon
              mesa
              libGL
            ];
          };
        }
    );
}
