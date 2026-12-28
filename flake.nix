{
  description = "Bevy + Rust development template with Nix";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay.url = "github:oxalica/rust-overlay";
    rust-overlay.inputs.nixpkgs.follows = "nixpkgs";
    backlog-md = {
      url = "github:MrLesk/Backlog.md";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.flake-utils.follows = "flake-utils";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      rust-overlay,
      backlog-md,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ (import rust-overlay) ];
        };

        lib = pkgs.lib;

        rustToolchain = pkgs.rust-bin.stable."1.100.1".default.override {
          extensions = [
            "rust-src"
            "rustfmt"
            "clippy"
            "rust-analyzer"
          ];
          targets = [
            "wasm32-unknown-unknown"
          ];
        };

        backlogPackage = backlog-md.packages.${system}.default;

        tiledPackage =
          if pkgs.stdenv.hostPlatform.isLinux then
            pkgs.tiled
          else
            pkgs.stdenvNoCC.mkDerivation {
              pname = "tiled";
              version = "1.12.2";
              src = pkgs.fetchurl {
                url = "https://github.com/mapeditor/tiled/releases/download/v1.12.2/Tiled-1.12.2_macOS-13+.zip";
                sha256 = "75712ec3a892701a9b2b7a12e44d636a1dbbe4caa6bb8bba729e697bd8a80433";
              };
              nativeBuildInputs = [ pkgs.unzip pkgs.makeWrapper ];
              dontUnpack = true;
              installPhase = ''
                mkdir -p "$out/Applications" "$out/bin"
                unzip "$src" -d "$out/Applications"
                makeWrapper "$out/Applications/Tiled.app/Contents/MacOS/Tiled" "$out/bin/tiled"
              '';
              meta.platforms = pkgs.lib.platforms.darwin;
            };

        wasmBindgenCliVersion = "0.2.130";
        wasmBindgenCliSource = pkgs.fetchCrate {
          pname = "wasm-bindgen-cli";
          version = wasmBindgenCliVersion;
          sha256 = "sha256-9Og1O/6/VC3sc5hBjoIWBErmLW2UHGMsTQO+6+m/dng=";
        };
        wasmBindgenCliCargoDeps = pkgs.rustPlatform.fetchCargoVendor {
          name = "wasm-bindgen-cli-${wasmBindgenCliVersion}";
          src = wasmBindgenCliSource;
          hash = "sha256-j81sUf1m5yXU4FJfGj7GV+hdqVCV8mRmNb0QIsMCjqw=";
        };
        wasmBindgenCli = (pkgs.callPackage "${pkgs.path}/pkgs/build-support/wasm-bindgen-cli" { }) {
          version = wasmBindgenCliVersion;
          src = wasmBindgenCliSource;
          cargoDeps = wasmBindgenCliCargoDeps;
        };

        linuxLibs = lib.optionals pkgs.stdenv.hostPlatform.isLinux (
          with pkgs;
          [
            alsa-lib
            # gilrs needs the host udev hotplug stream for gamepad disconnects.
            udev
            vulkan-loader
            wayland
            libxkbcommon
            libx11
            libxcursor
            libxi
            libxrandr
          ]
        );

        bevyLibraryPath = lib.optionalString pkgs.stdenv.hostPlatform.isLinux (
          lib.makeLibraryPath linuxLibs + ":/run/opengl-driver/lib"
        );

        # Expose the Bevy runtime libraries only to cargo and the processes it
        # launches, leaving LD_LIBRARY_PATH untouched for other applications.
        cargoWithBevyLibs = pkgs.writeShellScriptBin "cargo" ''
          if [ -n "${bevyLibraryPath}" ]; then
            export LD_LIBRARY_PATH="${bevyLibraryPath}''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
          fi
          exec "${rustToolchain}/bin/cargo" "$@"
        '';

        corePackages = with pkgs; [
          rustToolchain
          pkg-config
          clang
          cmake
          git
          just
          tiledPackage
          backlogPackage
          wasmBindgenCli
          zip
          unzip
          python3
          neovim
          bacon
          cargo-watch
          cargo-nextest
          fd
          ripgrep
          tree
          libiconv
        ];

        mkBevyShell = extraPackages: pkgs.mkShell {
          packages = corePackages ++ extraPackages ++ linuxLibs;

          shellHook = ''
            ${lib.optionalString pkgs.stdenv.hostPlatform.isLinux ''
              export PATH="${cargoWithBevyLibs}/bin:$PATH"
            ''}
            export RUST_SRC_PATH="${rustToolchain}/lib/rustlib/src/rust/library"
            export LIBCLANG_PATH="${pkgs.llvmPackages.libclang.lib}/lib"
            export CARGO_INCREMENTAL=1
            export RUST_BACKTRACE=1

            if [ "$(uname)" = "Darwin" ]; then
              if ! xcode-select -p >/dev/null 2>&1; then
                echo 'error: Xcode Command Line Tools missing. Run: xcode-select --install'
              else
                export SDKROOT="$(xcrun --sdk macosx --show-sdk-path 2>/dev/null || true)"
              fi
            fi

            echo "Bevy Rust shell ready"
            echo "rustc: $(rustc --version)"
            echo "cargo: $(cargo --version)"

            if [[ $- == *i* ]]; then
              user_shell=""
              if [ "$(uname)" = "Darwin" ] && command -v dscl >/dev/null 2>&1; then
                user_shell="$(dscl . -read "/Users/$USER" UserShell 2>/dev/null | sed 's/^UserShell: //')"
              elif command -v getent >/dev/null 2>&1; then
                user_shell="$(getent passwd "$USER" 2>/dev/null | cut -d: -f7)"
              fi

              if [ -n "$user_shell" ] && [ -x "$user_shell" ]; then
                export SHELL="$user_shell"
                exec "$user_shell" -l
              fi
            fi
          '';
        };
      in
      {
        devShells = {
          default = mkBevyShell [ ];
          assets = mkBevyShell (with pkgs; [
            imagemagick
            pngquant
            ffmpeg
          ]);
        };
      }
    );
}
