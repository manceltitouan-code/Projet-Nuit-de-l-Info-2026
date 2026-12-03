{ pkgs, ... }:

{
  languages.rust = {
    enable = true;
    channel = "stable";
    targets = [ "wasm32-unknown-unknown" ];
  };

  packages = with pkgs; [
    dioxus-cli # fournit `dx`
    wasm-bindgen-cli
    binaryen # wasm-opt
    pkg-config
    openssl
    # deps desktop (webview)
    webkitgtk_4_1
    gtk3
    libsoup_3
    xdotool
  ];

  git-hooks.hooks = {
    rustfmt.enable = true;
    clippy.enable = true;
  };
}
