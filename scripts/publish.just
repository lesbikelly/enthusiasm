# Publish all
[group('publish')]
publish_all: publish_core publish_mips32 publish_tui

[group('publish')]
publish_core:
    cargo publish -p enthusiasm-core

[group('publish')]
publish_mips32:
    cargo publish -p enthusiasm-mips32

[group('publish')]
publish_tui:
    cargo publish -p enthusiasm-tui
