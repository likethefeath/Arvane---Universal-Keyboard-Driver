Add-Type -AssemblyName System.Drawing

$srcPath = Resolve-Path "icons/icon.png"
$dstPath = Join-Path (Get-Location) "icons/icon.ico"
$src = [System.Drawing.Image]::FromFile($srcPath)

$sizes = @(16, 24, 32, 48, 64, 128, 256)
$pngStreams = @()

foreach ($sz in $sizes) {
    $bmp = New-Object System.Drawing.Bitmap($sz, $sz)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.DrawImage($src, 0, 0, $sz, $sz)
    $g.Dispose()

    # Also save individual png for tray / web / window use
    $bmp.Save("icons/icon_${sz}x${sz}.png", [System.Drawing.Imaging.ImageFormat]::Png)

    # Export raw RGBA buffer for instant compile-time embedding
    $rect = New-Object System.Drawing.Rectangle(0, 0, $sz, $sz)
    $bmpData = $bmp.LockBits($rect, [System.Drawing.Imaging.ImageLockMode]::ReadOnly, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $rawBytes = New-Object byte[] ($sz * $sz * 4)
    [System.Runtime.InteropServices.Marshal]::Copy($bmpData.Scan0, $rawBytes, 0, $rawBytes.Length)
    $bmp.UnlockBits($bmpData)
    # Convert BGRA to RGBA
    for ($idx = 0; $idx -lt $rawBytes.Length; $idx += 4) {
        $b = $rawBytes[$idx]
        $r = $rawBytes[$idx + 2]
        $rawBytes[$idx] = $r
        $rawBytes[$idx + 2] = $b
    }
    [System.IO.File]::WriteAllBytes("icons/icon_${sz}x${sz}.rgba", $rawBytes)

    $ms = New-Object System.IO.MemoryStream
    $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
    $pngStreams += ,$ms.ToArray()
}
$src.Dispose()

$fs = [System.IO.File]::Create($dstPath)
$bw = New-Object System.IO.BinaryWriter($fs)

# ICONDIR header
$bw.Write([uint16]0) # Reserved
$bw.Write([uint16]1) # Type 1 = Icon
$bw.Write([uint16]$sizes.Count) # Image count

$offset = 6 + ($sizes.Count * 16)

for ($i = 0; $i -lt $sizes.Count; $i++) {
    $sz = $sizes[$i]
    $data = $pngStreams[$i]
    $w = if ($sz -ge 256) { 0 } else { [byte]$sz }
    $h = if ($sz -ge 256) { 0 } else { [byte]$sz }

    $bw.Write([byte]$w)
    $bw.Write([byte]$h)
    $bw.Write([byte]0) # Color count
    $bw.Write([byte]0) # Reserved
    $bw.Write([uint16]1) # Planes
    $bw.Write([uint16]32) # Bit count
    $bw.Write([uint32]$data.Length) # Bytes in res
    $bw.Write([uint32]$offset) # Offset
    $offset += $data.Length
}

foreach ($data in $pngStreams) {
    $bw.Write($data)
}

$bw.Close()
$fs.Close()

Write-Host "Generated icons/icon.ico successfully! Size:" (Get-Item $dstPath).Length "bytes."
