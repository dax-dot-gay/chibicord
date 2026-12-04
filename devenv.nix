{
    pkgs,
    ...
}:

{
    packages = [ pkgs.git ];
    languages.rust.enable = true;
    scripts.dev.exec = ''
        cd $(git rev-parse --show-toplevel)
        cargo run -- -v -c chibicord.dev.secret.json -c chibicord.dev.json
    '';
}
