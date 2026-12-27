# Code signing policy

Proposed provider after acceptance. Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

Authors, reviewers and release approvers are managed by [t1rbo](https://github.com/t1rbo). Each release requires a manual SignPath approval. The Windows build runs from source and sends only the installer for signing. The release workflow checks Authenticode before distributing the signed artifact.

## Privacy

Hardware diagnostics run locally. If Java 8 x64 is missing, ChunkLab downloads the Temurin runtime from Adoptium on GitHub. Hardware measurements are not transmitted.

The launcher contacts Ely.by for login, session renewal, logout and skin previews. Passwords and one-time codes are used for login. Remembered session tokens are protected by Windows DPAPI. Public player names are sent to the skin service. The installer may contact Microsoft for WebView2. Installing, checking or launching a game downloads files from Mojang, Forge and GitHub. Minecraft, Forge, Ely.by and third-party mods have their own network behavior.

The optional 2FA login mode requires the Ely.by challenge and keeps that session in memory only. Enable two-factor authentication at Ely.by first.

The launcher sends the game token through a pipe to Java 8. The OS command line does not contain the token. Game code and mods still have access to the session in memory. Install only trusted mods.

## Configuration

### Unsigned previews

First push the tag `v<version>-preview` pointing at the tested commit. The workflow checks that the tag resolves to the same commit as the build.

Changing `releases/preview.json` on main publishes an unsigned GitHub prerelease. Only update it intentionally after a successful Windows push build. Set the version, full commit SHA and numeric run ID and include matching notes in `releases/<version>.md`. The workflow checks the run origin, commit and conclusion before attaching the installer and its SHA-256 checksum. Each preview version must be unique.

### Signed builds

Connect the repository to SignPath via its GitHub integration. Configure an artifact for a ZIP containing the single PE file `ChunkLab-Setup-x64.exe` with ProductName ChunkLab. Require manual approval and restrict requests to the Windows workflow on main. Set repository variables SIGNPATH_ORGANIZATION_ID, SIGNPATH_PROJECT_SLUG, SIGNPATH_POLICY_SLUG, SIGNPATH_ARTIFACT_SLUG and the Actions secret SIGNPATH_API_TOKEN. Run Windows manually on main with signing enabled. The signed file will be available as the signed-installer artifact.
