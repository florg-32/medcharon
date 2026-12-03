{
  description = "medcharon";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    { nixpkgs, rust-overlay, ... }:
    let
      pkgs = import nixpkgs {
        system = "x86_64-linux";
        overlays = [ (import rust-overlay) ];
      };
      rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
      rustPlatform = pkgs.makeRustPlatform {
        cargo = rustToolchain;
        rustc = rustToolchain;
      };
    in
    {
      packages.x86_64-linux.default = rustPlatform.buildRustPackage {
        pname = "medcharon";
        version = "0.1.0";
        src = ./.;
        cargoLock.lockFile = ./Cargo.lock;

        nativeBuildInputs = with pkgs; [
          dioxus-cli
          wasm-bindgen-cli
          binaryen
        ];

        buildPhase = ''
          runHook preBuild
          export HOME=$TMPDIR
          dx bundle --platform web --release --offline
          runHook postBuild
        '';

        installPhase = ''
          runHook preInstall
          cp -r dist/public $out
          runHook postInstall
        '';

        doCheck = false;
      };

      devShells.x86_64-linux.default = pkgs.mkShell {
        packages = with pkgs; [
          dioxus-cli
          wasm-bindgen-cli
          rustToolchain
        ];
      };
    };
}
