Add-Type -AssemblyName System.Drawing
$root = Split-Path $PSScriptRoot -Parent
$manifest = Get-Content (Join-Path $root 'public/fleck/Fleck.json') -Raw | ConvertFrom-Json
$frame = $manifest.animations.idle.frames[0]
$sheet = [System.Drawing.Image]::FromFile((Join-Path $root 'public/fleck/Fleck-Sprites.png'))
$image = [System.Drawing.Bitmap]::new(1200, 630)
$graphics = [System.Drawing.Graphics]::FromImage($image)
try {
    $graphics.Clear([System.Drawing.ColorTranslator]::FromHtml('#21252b'))
    $graphics.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $graphics.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit
    $panel = [System.Drawing.SolidBrush]::new([System.Drawing.ColorTranslator]::FromHtml('#282c34'))
    $accent = [System.Drawing.SolidBrush]::new([System.Drawing.ColorTranslator]::FromHtml('#ff9852'))
    $text = [System.Drawing.SolidBrush]::new([System.Drawing.ColorTranslator]::FromHtml('#e5eaf2'))
    $muted = [System.Drawing.SolidBrush]::new([System.Drawing.ColorTranslator]::FromHtml('#abb2bf'))
    $titleFont = [System.Drawing.Font]::new('Segoe UI', 64, [System.Drawing.FontStyle]::Bold)
    $bodyFont = [System.Drawing.Font]::new('Segoe UI', 27)
    $codeFont = [System.Drawing.Font]::new('Consolas', 25)
    $graphics.FillRectangle($panel, 48, 48, 1104, 534)
    $graphics.FillRectangle($accent, 48, 48, 1104, 4)
    $graphics.DrawString('Oxidise', $titleFont, $text, 96, 104)
    $graphics.DrawString('Python to Rust learning playground', $bodyFont, $muted, 100, 211)
    $graphics.DrawString('Python   →   Rust', $codeFont, $accent, 100, 307)
    $graphics.DrawString('scores = [12, 18, 20]', $codeFont, $text, 100, 369)
    $graphics.DrawString('let scores = vec![12, 18, 20];', $codeFont, $text, 100, 414)
    $graphics.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::NearestNeighbor
    $graphics.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::Half
    $dest = [System.Drawing.Rectangle]::new(787, 136, 288, 288)
    $src = [System.Drawing.Rectangle]::new($frame.x, $frame.y, $frame.w, $frame.h)
    $graphics.DrawImage($sheet, $dest, $src, [System.Drawing.GraphicsUnit]::Pixel)
    $image.Save((Join-Path $root 'public/preview.png'), [System.Drawing.Imaging.ImageFormat]::Png)
} finally {
    $graphics.Dispose()
    $image.Dispose()
    $sheet.Dispose()
}
