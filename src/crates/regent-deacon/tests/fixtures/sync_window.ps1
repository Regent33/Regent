# The window the live sync test drives: "Regent Sync Test", a big label and a
# "Next" button. A click shows a spinner at once (dots cycling, so the screen
# is visibly repainting), then 100-800 ms later, randomly, replaces it with a
# fresh word. That is how real apps load, and what a settle check must outwait.
#
#   powershell -NoProfile -STA -File sync_window.ps1 -Log <file>
#
# Each new word is appended to <file> as it appears. Once shown, the window's
# screen bounds ("left top width height", physical pixels) go to <file>.geom.
param([Parameter(Mandatory = $true)][string]$Log)

Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -TypeDefinition 'using System.Runtime.InteropServices; public static class SyncDpi { [DllImport("user32.dll")] public static extern bool SetProcessDPIAware(); }'
[void][SyncDpi]::SetProcessDPIAware()
[System.Windows.Forms.Application]::EnableVisualStyles()

$words = 'ORANGE', 'CEDAR', 'MANGO', 'PEBBLE', 'LANTERN', 'VIOLET', 'HARBOR', 'THIMBLE', 'CACTUS', 'BISCUIT', 'ANCHOR', 'WILLOW'
$script:last = ''
$script:frame = 0

$form = New-Object System.Windows.Forms.Form
$form.Text = 'Regent Sync Test'
$form.Size = New-Object System.Drawing.Size(900, 520)
$form.StartPosition = 'CenterScreen'
$form.TopMost = $true

$label = New-Object System.Windows.Forms.Label
$label.Dock = 'Fill'
$label.TextAlign = 'MiddleCenter'
# 48 pt fits the longest word ("LANTERN-28") on one line in 900 px; at 80 pt
# it wrapped, and vision read "LANTERN-" and "28" as two lines.
$label.Font = New-Object System.Drawing.Font('Segoe UI', 48, [System.Drawing.FontStyle]::Bold)
$label.Text = 'READY'

$button = New-Object System.Windows.Forms.Button
$button.Text = 'Next'
$button.Dock = 'Bottom'
$button.Height = 110
$button.Font = New-Object System.Drawing.Font('Segoe UI', 28)

$form.Controls.Add($label)
$form.Controls.Add($button)

$spinner = New-Object System.Windows.Forms.Timer
$spinner.Interval = 60
$spinner.Add_Tick({
    $script:frame = ($script:frame + 1) % 3
    $label.Text = '.' * ($script:frame + 1)
})

$delay = New-Object System.Windows.Forms.Timer
$delay.Add_Tick({
    $delay.Stop()
    $spinner.Stop()
    do {
        $word = '{0}-{1}' -f (Get-Random -InputObject $words), (Get-Random -Maximum 100)
    } while ($word -eq $script:last)
    $script:last = $word
    $label.Text = $word
    Add-Content -LiteralPath $Log -Value $word
})

$button.Add_Click({
    if ($delay.Enabled) { return }
    $label.Text = '...'
    $spinner.Start()
    $delay.Interval = Get-Random -Minimum 100 -Maximum 801
    $delay.Start()
})

$form.Add_Shown({
    $form.Activate()
    $b = $form.Bounds
    Set-Content -LiteralPath "$Log.geom" -Value ('{0} {1} {2} {3}' -f $b.Left, $b.Top, $b.Width, $b.Height)
})

[void]$form.ShowDialog()
