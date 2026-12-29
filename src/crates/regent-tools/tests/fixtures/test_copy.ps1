# A small window for the computer-use tests, titled TEST COPY. It has the things
# that are easy to get wrong: two buttons with one name, one that is greyed out,
# one behind something else. $Folder gets places.json (physical pixels) and
# log.txt, one line for everything that reached it. It closes itself.
# With -Asks it shows a message box, which has an OK button of its own; with
# -Twin a second window of the same program beside it.
param([string]$Folder, [int]$Seconds = 50, [string]$Title = 'TEST COPY', [int]$X = 60, [int]$Y = 60, [switch]$Asks, [switch]$Twin)
Add-Type -Name Dpi -Namespace Win -MemberDefinition '[DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(System.IntPtr c);'
[void][Win.Dpi]::SetProcessDpiAwarenessContext([IntPtr](-4))
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
[System.Windows.Forms.Application]::EnableVisualStyles()
$started = [Diagnostics.Stopwatch]::StartNew()
$log = [IO.StreamWriter]::new((Join-Path $Folder 'log.txt'), $false, [Text.UTF8Encoding]::new($false))
$log.AutoFlush = $true
function Note($what) { $log.WriteLine($what) }
$form = New-Object System.Windows.Forms.Form
$form.Text = $Title; $form.StartPosition = 'Manual'; $form.SetBounds($X, $Y, 620, 560)
$form.Font = New-Object System.Drawing.Font('Segoe UI', 9); $form.BackColor = 'White'
function Box($kind, $name, $text, $x, $y, $w, $h) {
  $c = New-Object "System.Windows.Forms.$kind"
  $c.Name = $name; $c.Text = $text; $c.SetBounds($x, $y, $w, $h); $form.Controls.Add($c); $c
}
$save = Box Button save 'Save' 10 10 130 44
$apply1 = Box Button apply1 'Apply' 150 10 130 44
$apply2 = Box Button apply2 'Apply' 290 10 130 44
$export = Box Button export 'Export...' 430 10 130 44; $export.Enabled = $false
$sheet = Box Label sheet '' 5 60 150 52; $sheet.BackColor = 'Gainsboro'
$buried = Box Button buried 'Archive' 10 64 130 44; $sheet.BringToFront()
$ok = Box Button ok 'OK' 10 460 100 40
$dark = Box CheckBox dark 'Dark mode' 170 64 160 44
$typed = Box TextBox typed '' 340 68 220 36; $typed.AccessibleName = 'Message'
$list = Box ListBox list '' 150 200 270 300
1..60 | ForEach-Object { [void]$list.Items.Add("Row $_") }
$tabs = Box TabControl tabs '' 10 120 560 70
foreach ($t in 'General', 'Colours', 'About') { $tabs.TabPages.Add($t) }
foreach ($b in $save, $apply1, $apply2, $export, $buried, $ok) { $b.Add_Click({ Note "click $($this.Name)" }) }
$dark.Add_CheckedChanged({ Note "dark $($dark.Checked)" })
$typed.Add_TextChanged({ Note "typed $($typed.Text)" })
$form.KeyPreview = $true
$form.Add_KeyDown({ Note "key $($_.KeyCode)" })
$list.Add_MouseDoubleClick({ Note "double $($list.SelectedItem)" })
$list.Add_MouseUp({ if ($_.Button -eq 'Right') { Note 'right list' } else { Note "row $($list.SelectedItem)" } })
$list.Add_MouseWheel({ Note "wheel $($_.Delta)" })
$list.Add_MouseDown({ $list.Focus() })
$tabs.Add_SelectedIndexChanged({ Note "tab $($tabs.SelectedTab.Text)" })
$form.Add_Resize({ Note "window $($form.WindowState)" })
$form.Add_FormClosed({ Note 'closed' })
$form.Add_Shown({
  $places = @{ window = $form.Handle.ToInt64() }
  if ($Twin) {
    $second = New-Object System.Windows.Forms.Form
    $second.Text = "$Title - twin"; $second.StartPosition = 'Manual'; $second.SetBounds($X + 640, $Y, 300, 200)
    $second.Show(); $places['twin'] = $second.Handle.ToInt64()
  }
  $form.Activate()
  foreach ($c in $form.Controls) { $r = $c.RectangleToScreen($c.ClientRectangle); $places[$c.Name] = @($r.X, $r.Y, $r.Width, $r.Height) }
  $places | ConvertTo-Json -Compress | Set-Content -LiteralPath (Join-Path $Folder 'places.tmp') -Encoding ascii
  Move-Item -LiteralPath (Join-Path $Folder 'places.tmp') (Join-Path $Folder 'places.json')
  if ($Asks) { [void][System.Windows.Forms.MessageBox]::Show($form, 'Keep it?', "$Title asks", 'OKCancel') }
})
$timer = New-Object System.Windows.Forms.Timer; $timer.Interval = 200
$timer.Add_Tick({ if ($started.Elapsed.TotalSeconds -gt $Seconds -or (Test-Path (Join-Path $Folder 'quit'))) { $form.Close() } })
$timer.Start()
[System.Windows.Forms.Application]::Run($form)
$log.Close()
