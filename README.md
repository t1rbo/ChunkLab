# ChunkLab

Windows x64 launcher for Minecraft Java Edition 1.12.2 with optional Forge 14.23.5.2860 and ChunkLab Core. Includes Ely.by profiles, a 3D skin preview, chunk timing, native Rust visibility calculations and optional rendering optimizations.

## Installation

Download the Windows installer from [Releases](https://github.com/t1rbo/ChunkLab/releases) or the unsigned development build from [Actions](https://github.com/t1rbo/ChunkLab/actions). The installer runs per user and installs WebView2 if required. Select a profile in the launcher and click «Установить». Game files are downloaded separately. A valid game license is required.

Starting with 0.4.0, installation and launch check the private runtime, JAVA_HOME and PATH for Java 8 x64. If missing, ChunkLab fetches Eclipse Temurin 8u514-b01 from Adoptium's GitHub releases, verifies SHA-256 and installs it in the launcher data folder. System Java and PATH are unchanged.

«Настройки» shows local hardware and a suggested starting profile. Automatic heap sizing uses available memory at launch (1–6 GiB). Existing manual limits are retained by default. Automatic graphics presets initialize missing options.txt files only. To update an existing profile, select the one-time graphics checkbox and launch or verify the selected installation. The previous file is backed up alongside it as options.txt.chunklab-backup. Close the game before restoring it.

Remove ChunkLab in Windows Settings under Installed apps. Game folders and saved sessions are retained. Sign out of each profile to remove its local session.

## Build

Run [ci.ps1](ci.ps1) on Windows x64 with Java 8, Rust stable MSVC and Visual Studio C++ build tools. The script builds the Forge core, Tauri launcher and NSIS installer. The installer is written to `ChunkLab-Setup-x64.exe`. See [workflow](.github/workflows/windows.yml).

## Code signing policy

[Signing policy and privacy information](SIGNING.md). SignPath integration is prepared. Development builds are unsigned.

## License

Original ChunkLab code is available under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. Onest and Unbounded have their own OFL licenses in hub/ui. Third-party dependencies retain their respective licenses.
