# The form of `computer_use_set.rs`: one of each control, telling form.json what they hold.
param([string]$Folder)
Add-Type -AssemblyName System.Windows.Forms,System.Drawing
[System.Windows.Forms.Application]::EnableVisualStyles()
$f=New-Object System.Windows.Forms.Form; $f.Text='Trip booking'; $f.Width=760; $f.Height=720; $f.StartPosition='CenterScreen'; $f.Font=New-Object System.Drawing.Font('Segoe UI',11); $f.AutoScaleMode='Dpi'
$script:y=16
function row($label,$c){ $l=New-Object System.Windows.Forms.Label; $l.Text=$label; $l.Left=20; $l.Top=$script:y+4; $l.Width=180; $c.Left=210; $c.Top=$script:y; if($c.Width -lt 300){$c.Width=300}; $c.AccessibleName=$label; $f.Controls.Add($l); $f.Controls.Add($c); $script:y+=46 }
$name=New-Object System.Windows.Forms.TextBox; row 'Name' $name
$mail=New-Object System.Windows.Forms.TextBox; row 'Email' $mail
$city=New-Object System.Windows.Forms.ComboBox; $city.DropDownStyle='DropDownList'; 'Baguio','Cebu','Davao','Manila','Palawan' | % { [void]$city.Items.Add($_) }; row 'City' $city
$dish=New-Object System.Windows.Forms.ComboBox; $dish.DropDownStyle='DropDown'; 'Rice','Noodles' | % { [void]$dish.Items.Add($_) }; row 'Dish' $dish
$guests=New-Object System.Windows.Forms.NumericUpDown; $guests.Minimum=1; $guests.Maximum=9; row 'Guests' $guests
$date=New-Object System.Windows.Forms.DateTimePicker; $date.Format='Short'; $date.Value=[datetime]'2027-01-10'; row 'Arrival' $date
$breakfast=New-Object System.Windows.Forms.CheckBox; $breakfast.Text='Breakfast'; row 'Extras' $breakfast; $breakfast.AccessibleName='Breakfast'
$slow=New-Object System.Windows.Forms.TrackBar; $slow.Maximum=10; row 'Budget' $slow
$wish=New-Object System.Windows.Forms.TextBox; $wish.Multiline=$true; $wish.Height=110; row 'Wishes' $wish; $wish.Text="We arrive on Friday. A quiet room, please."
$script:y+=80
$save=New-Object System.Windows.Forms.Button; $save.Text='Save booking'; $save.Left=210; $save.Top=$script:y; $save.Width=160; $save.Height=40; $f.Controls.Add($save)
$clear=New-Object System.Windows.Forms.Button; $clear.Text='Clear all'; $clear.Left=390; $clear.Top=$script:y; $clear.Width=120; $clear.Height=40; $f.Controls.Add($clear)
$told=New-Object System.Windows.Forms.Label; $told.Left=210; $told.Top=$script:y+48; $told.Width=400; $f.Controls.Add($told)
$script:saved=0
function out(){ @{name=$name.Text;mail=$mail.Text;city=[string]$city.SelectedItem;dish=$dish.Text;guests=[int]$guests.Value;date=$date.Value.ToString('yyyy-MM-dd');breakfast=$breakfast.Checked;budget=$slow.Value;wish=$wish.Text;saved=$script:saved} | ConvertTo-Json -Compress | Set-Content -Encoding utf8 "$Folder\form.json" }
$save.Add_Click({ $script:saved++; $told.Text='Saved.'; out }); $clear.Add_Click({ $name.Text='';$mail.Text='';$told.Text='Cleared.'; out })
$t=New-Object System.Windows.Forms.Timer; $t.Interval=150; $t.Add_Tick({ out }); $t.Start()
$f.Add_Shown({ $f.Activate(); $PID | Set-Content "$Folder\form.pid" }); [void]$f.ShowDialog()
