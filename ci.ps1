$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
function Get-Dependency([string]$name,[string]$url,[string]$hash) {
    $file = Join-Path $PWD "build/$name"
    if (!(Test-Path $file)) { Invoke-WebRequest $url -OutFile $file }
    if ((Get-FileHash $file).Hash -ne $hash) { throw "Invalid SHA256 for $name" }
}
New-Item -ItemType Directory -Force build/classes,ChunkLab-Installer | Out-Null
Get-Dependency ecj.jar https://repo.maven.apache.org/maven2/org/eclipse/jdt/ecj/3.26.0/ecj-3.26.0.jar AC0BA5876EAF7EBB47749A0D1BE179C51F194B9DD0B875D1C09E1B530F5A2DB5
Get-Dependency asm.jar https://repo.maven.apache.org/maven2/org/ow2/asm/asm-debug-all/5.2/asm-debug-all-5.2.jar 254B82BEC9DA4F8EFBC8B1F93AB2B87F7465227A82B36CF3D05D9E77A0E8DD2E
Get-Dependency launch.jar https://libraries.minecraft.net/net/minecraft/launchwrapper/1.12/launchwrapper-1.12.jar 57F402B626D16CC2705BF2A37ADD7ADBB074F0CA3B3102FA6E23AA303DAE682F
Get-Dependency forge.jar https://maven.minecraftforge.net/net/minecraftforge/forge/1.12.2-14.23.5.2860/forge-1.12.2-14.23.5.2860-universal.jar CD3FBF85D7CA744507FD6A37A41B90122D43E616A4F8962332B1B658655E8A64
Get-Dependency nsis.zip https://downloads.sourceforge.net/project/nsis/NSIS%203/3.11/nsis-3.11.zip C7D27F780DDB6CFFB4730138CD1591E841F4B7EDB155856901CDF5F214394FA1
Expand-Archive build/nsis.zip build -Force
if (!(Test-Path build/MicrosoftEdgeWebview2Setup.exe)) {
    Invoke-WebRequest 'https://go.microsoft.com/fwlink/p/?LinkId=2124703' -OutFile build/MicrosoftEdgeWebview2Setup.exe
}
java -jar build/ecj.jar -8 -encoding UTF-8 -cp "build/asm.jar;build/forge.jar;build/launch.jar" -d build/classes src/lab/*.java
if ($LASTEXITCODE) {throw 'Core Java build failed'}
rustc --crate-type cdylib -O native.rs -o build/classes/chunklab.dll
if ($LASTEXITCODE) {throw 'Native build failed'}
"Manifest-Version: 1.0`r`nFMLCorePlugin: lab.Plugin`r`n" | Set-Content build/manifest.mf -Encoding ASCII
jar cfm ChunkLab-1.12.2.jar build/manifest.mf -C build/classes lab -C build/classes chunklab.dll
if ($LASTEXITCODE) {throw 'JAR build failed'}
cargo test --locked --manifest-path hub/Cargo.toml
if ($LASTEXITCODE) {throw 'Tests failed'}
cargo build --locked --release --manifest-path hub/Cargo.toml
if ($LASTEXITCODE) {throw 'Launcher build failed'}
Copy-Item hub/target/release/chunklab.exe ChunkLab-Installer/ChunkLab.exe
Copy-Item hub/target/release/WebView2Loader.dll ChunkLab-Installer/
& ./setup.ps1
