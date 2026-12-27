# A window to practise on: it writes down everything the mouse and keyboard do
# to it, so a test can tell what really arrived. Closes itself after $Seconds.
# $Folder gets places.json (where each thing is, in physical pixels) and log.txt.
param([string]$Folder, [int]$Seconds = 60)
Add-Type -Name Dpi -Namespace Win -MemberDefinition '[DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(System.IntPtr c);'
[void][Win.Dpi]::SetProcessDpiAwarenessContext([IntPtr](-4))
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
[System.Windows.Forms.Application]::EnableVisualStyles()
$started = [Diagnostics.Stopwatch]::StartNew()
$log = [IO.StreamWriter]::new((Join-Path $Folder 'log.txt'), $false, [Text.UTF8Encoding]::new($false))
$log.AutoFlush = $true
function Note($what) { $log.WriteLine($what) }
function Box($kind, $name, $text, $x, $y, $w, $h, $colour) {
  $c = New-Object "System.Windows.Forms.$kind"
  $c.Name = $name; $c.Text = $text; $c.SetBounds($x, $y, $w, $h); $c.BackColor = $colour
  if ($kind -eq 'Label') { $c.TextAlign = 'MiddleCenter' }
  $form.Controls.Add($c); $c
}
$form = New-Object System.Windows.Forms.Form
$form.Text = 'Regent practice window'; $form.StartPosition = 'Manual'; $form.TopMost = $true
$form.SetBounds(80, 80, 1100, 760); $form.Font = New-Object System.Drawing.Font('Segoe UI', 11)
$form.BackColor = 'White'
$press = Box Button press 'Press here' 40 30 220 60 'Gainsboro'
$twice = Box Label twice 'Knock twice' 300 30 220 60 'LightYellow'
$wheel = Box Label wheel 'Scroll over me' 560 30 260 60 'Honeydew'
$card = Box Label card 'Blue card' 40 130 220 70 'LightSkyBlue'
$drop = Box Label drop 'Drop zone' 760 260 260 110 'MistyRose'
$typed = Box TextBox typed '' 40 260 600 44 'White'
$words = Box Label words ("Regent can read this paragraph on its own. The harbour lights were`nstill burning when the last boat came home. Nobody had waited for it.`nCosts stayed flat.") 40 420 1000 130 'White'
$words.TextAlign = 'TopLeft'
$press.Add_Click({ Note 'press click' })
$twice.Add_MouseDoubleClick({ Note "twice double $($_.Button)" })
$twice.Add_MouseClick({ Note "twice single $($_.Button)" })
$wheel.Add_MouseEnter({ $wheel.Focus() })
$form.Add_MouseWheel({ $p = $wheel.RectangleToScreen($wheel.ClientRectangle); if ($p.Contains($form.PointToScreen($_.Location))) { Note "wheel $($_.Delta)" } })
$card.Add_MouseDown({ $script:moves = 0; Note 'card down' })
$card.Add_MouseMove({ if ($_.Button -eq 'Left') { $script:moves++ } })
$card.Add_MouseUp({
  $over = $drop.RectangleToScreen($drop.ClientRectangle).Contains([Windows.Forms.Cursor]::Position)
  Note "card up over-drop=$over moves=$($script:moves)"
})
$typed.Add_TextChanged({ Note "typed $($typed.Text)" })
$typed.Add_KeyDown({ if ($_.Control -and $_.KeyCode -eq 'A') { Note 'keys ctrl+a' } })
$form.Add_Shown({
  $form.Activate()
  $places = @{}
  foreach ($c in $form.Controls) { $r = $c.RectangleToScreen($c.ClientRectangle); $places[$c.Name] = @($r.X, $r.Y, $r.Width, $r.Height) }
  # Where words of the paragraph are drawn, by the window's own measure.
  $g = $words.CreateGraphics(); $origin = $words.PointToScreen([Drawing.Point]::Empty)
  $format = New-Object System.Drawing.StringFormat([System.Drawing.StringFormat]::GenericTypographic)
  $wide = { param($t) [int][Windows.Forms.TextRenderer]::MeasureText($g, $t, $form.Font, [Drawing.Size]::Empty, 'NoPadding').Width }
  $lines = $words.Text -split "`n"; $height = $form.Font.Height
  $at = { param($line, $text) $before = $lines[$line].Substring(0, $lines[$line].IndexOf($text)); @(($origin.X + (& $wide $before)), ($origin.Y + $line * $height), (& $wide $text), $height) }
  $places['harbour'] = & $at 0 'harbour'
  $places['sentence1'] = & $at 0 'The harbour lights were'
  $places['sentence2'] = & $at 1 'still burning when the last boat came home.'
  $places | ConvertTo-Json -Compress | Set-Content -LiteralPath (Join-Path $Folder 'places.tmp') -Encoding ascii
  Move-Item -LiteralPath (Join-Path $Folder 'places.tmp') (Join-Path $Folder 'places.json')
})
$timer = New-Object System.Windows.Forms.Timer; $timer.Interval = 200
$timer.Add_Tick({ if ($started.Elapsed.TotalSeconds -gt $Seconds -or (Test-Path (Join-Path $Folder 'quit'))) { $form.Close() } })
$timer.Start()
[System.Windows.Forms.Application]::Run($form)
$log.Close()
