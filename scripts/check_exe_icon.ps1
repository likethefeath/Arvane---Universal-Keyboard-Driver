param([string]$target = "keyforge.exe")
Add-Type -AssemblyName System.Drawing
$exePath = Resolve-Path $target
$icon = [System.Drawing.Icon]::ExtractAssociatedIcon($exePath)
Write-Host "Target: $exePath"
Write-Host "Extracted Icon Width:" $icon.Width "Height:" $icon.Height
$bmp = $icon.ToBitmap()
$bmp.Save("extracted_icon.png")
Write-Host "Color at (16, 8):" ($bmp.GetPixel(16, 8).ToString())
Write-Host "Color at (0, 0):" ($bmp.GetPixel(0, 0).ToString())
$bmp.Dispose()
