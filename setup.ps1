param([switch]$Smoke, [switch]$StaticLoader)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$signature = Get-AuthenticodeSignature 'build/MicrosoftEdgeWebview2Setup.exe'
if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notlike 'CN=Microsoft Corporation,*') {
    throw 'Microsoft WebView2 bootstrapper signature failed'
}
Add-Type -AssemblyName System.Drawing
$bitmap = [Drawing.Bitmap]::new(164,314,[Drawing.Imaging.PixelFormat]::Format24bppRgb)
$graphics = [Drawing.Graphics]::FromImage($bitmap)
function Get-PaletteColor([string]$value) {
    [Drawing.ColorTranslator]::FromHtml($value)
}
$sky = [Drawing.Drawing2D.LinearGradientBrush]::new(
    [Drawing.Rectangle]::new(0,0,164,314),(Get-PaletteColor '#10172e'),(Get-PaletteColor '#aa8dcf'),90.0)
$graphics.FillRectangle($sky,0,0,164,314)
$random=[Random]::new(17)
for ($i=0; $i -lt 90; $i++) {
    $graphics.FillRectangle([Drawing.Brushes]::LightCyan,$random.Next(164),$random.Next(202),1,1)
}
$graphics.FillEllipse([Drawing.Brushes]::LemonChiffon,100,172,34,34)
$layer=0
foreach ($color in '#625786','#393d6b','#1c2c47','#101829') {
    $brush=[Drawing.SolidBrush]::new((Get-PaletteColor $color))
    for ($x=0; $x -lt 164; $x+=4) {
        $height=102-21*$layer+15*[Math]::Cos($x/19.0+$layer*2)+$random.Next(7)
        $graphics.FillRectangle($brush,$x,314-$height,4,$height)
    }
    $brush.Dispose()
    $layer++
}
$graphics.DrawIcon([Drawing.Icon]::new((Resolve-Path 'hub/icons/icon.ico').Path),[Drawing.Rectangle]::new(50,46,64,64))
$font=[Drawing.Font]::new('Segoe UI',16,[Drawing.FontStyle]::Bold)
$left=(164-$graphics.MeasureString('ChunkLab',$font).Width)/2
$graphics.DrawString('ChunkLab',$font,[Drawing.Brushes]::White,$left,116)
$bitmap.Save((Join-Path $PWD 'build/wizard.bmp'),[Drawing.Imaging.ImageFormat]::Bmp)
$graphics.Dispose()
$bitmap.Dispose()
$options=@('/V2','/INPUTCHARSET','UTF8')
if ($Smoke) { $options+='/DSMOKE' }
if ($StaticLoader) { $options+='/DSTATIC_LOADER' }
$compiler = "./build/nsis-3.11/Bin/makensis.exe"
if (!(Test-Path $compiler)) { $compiler = "${env:ProgramFiles(x86)}\NSIS\makensis.exe" }
& $compiler @options setup.nsi
if ($LASTEXITCODE) {throw 'NSIS build failed'}

