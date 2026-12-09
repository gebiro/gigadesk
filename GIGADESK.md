# GigaDesk

GigaDesk é uma versão personalizada do [RustDesk](https://github.com/rustdesk/rustdesk), distribuída sob a mesma
licença (GNU AGPL-3.0). Este repositório contém o código-fonte completo do motor de acesso remoto usado pelo GigaDesk.

Alterações em relação ao RustDesk:

- `src/gigadesk.rs`: nome do aplicativo (GigaDesk), servidor próprio embutido e opções padrão do cliente.
- `src/common.rs`: chamada a `gigadesk::apply_branding()` ao carregar a configuração.
- `res/` e `flutter/`: ícones da marca.
- `.github/workflows/gigadesk-windows.yml`: compilação para Windows x64 e publicação em Releases.
