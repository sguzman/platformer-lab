{ pkgs ? (builtins.getFlake "github:NixOS/nixpkgs/8ffbc60b79e394393670d18a3c9a6b3d72aac6eb").legacyPackages.${builtins.currentSystem} }:
pkgs.mkShell {
  nativeBuildInputs = [
    pkgs.rustPackages_1_99.rustc
    pkgs.rustPackages_1_99.cargo
    pkgs.pkg-config
    pkgs.gcc
    pkgs.binutils
  ];
  buildInputs = [ pkgs.SDL2 ];
}
