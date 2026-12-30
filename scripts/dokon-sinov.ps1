# Örnatilgan Store paketini tekşiradi: oyna oçiladi, avtomatik işga tuşiş röyxatda,
# boşqa dasturlarning avtomatik işga tuşişini öçiriş haqiqiy tizimga yetadi.
# Faqat bir martalik CI maşinasida işlatiladi (.github/workflows/dokon.yml).
$ErrorActionPreference = "Stop"
if (-not $env:GITHUB_ACTIONS) { throw "Bu tekşiruv faqat CI maşinasi uçun" }
$package = Get-AppxPackage Jamoliddin.Vazifagir
if (-not $package) { throw "paket örnatilmadi" }
$family = $package.PackageFamilyName
New-Item -ItemType Directory -Force rasmlar | Out-Null

# Paket içida qilingan özgariş taşqarida ham körinişi kerak.
$run = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run"
$approved = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"
if (-not (Test-Path $run)) { New-Item $run -Force | Out-Null }
Set-ItemProperty $run "DokonSinov1" "C:\Windows\notepad.exe"
Set-ItemProperty $run "DokonSinov2" "C:\Windows\notepad.exe"
$startup = [Environment]::GetFolderPath("Startup")
New-Item -ItemType Directory -Force $startup | Out-Null
$file = Join-Path $startup "dokon-sinov.txt"
Set-Content $file "sinov"
$report = Join-Path $env:PUBLIC "dokon-sinov.txt"
Invoke-CommandInDesktopPackage -PackageFamilyName $family -AppId Vazifagir -Command (Join-Path $package.InstallLocation "store_startup.exe") -Args "DokonSinov1 DokonSinov2 dokon-sinov.txt $report"
for ($i = 0; $i -lt 60 -and -not (Test-Path $report); $i++) { Start-Sleep -Milliseconds 500 }
Start-Sleep 1
Get-Content $report
$failed = @()
if (-not (Select-String -Quiet "packaged=true" $report)) { $failed += "paket tanilmadi" }
$switch = (Get-ItemProperty $approved -ErrorAction SilentlyContinue).DokonSinov1
if (-not $switch -or $switch[0] -ne 3) { $failed += "öçiriş haqiqiy reyestrga yetmadi" }
if ((Get-ItemProperty $run).PSObject.Properties.Name -contains "DokonSinov2") { $failed += "Run yozuvi öçmadi" }
if (Test-Path $file) { $failed += "Startup papkasidagi fayl öçmadi" }

# Dasturning özi.
Start-Process "shell:AppsFolder\$family!Vazifagir"
$window = $null
for ($i = 0; $i -lt 120 -and -not $window; $i++) {
  Start-Sleep -Milliseconds 500
  $window = Get-Process argus -ErrorAction SilentlyContinue | Where-Object MainWindowHandle -ne 0 | Select-Object -First 1
}
if (-not $window) { $failed += "oyna oçilmadi" } else { "oyna: $($window.MainWindowTitle), $($window.Path)" }
Start-Sleep 8
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
function Save-Screen($name) {
  $size = [Windows.Forms.Screen]::PrimaryScreen.Bounds
  $image = New-Object Drawing.Bitmap $size.Width, $size.Height
  [Drawing.Graphics]::FromImage($image).CopyFromScreen(0, 0, 0, 0, $image.Size)
  $image.Save((Join-Path (Resolve-Path rasmlar) "$name.png"))
}
Save-Screen "store-oyna"
if (Get-Service ArgusPrivileged -ErrorAction SilentlyContinue) { $failed += "xizmat paydo böldi" }
$log = Get-ChildItem "$env:LOCALAPPDATA\Packages\$family\LocalCache", "$env:LOCALAPPDATA\dev.argus.taskmanager" -Recurse -Filter argus.log -ErrorAction SilentlyContinue | Select-Object -First 1
if ($log) { Get-Content $log.FullName -Tail 40 }
if (-not (Get-Process argus -ErrorAction SilentlyContinue)) { $failed += "dastur yopilib qoldi" }
Get-Process argus -ErrorAction SilentlyContinue | Stop-Process -Force
if ($failed) { throw ($failed -join "; ") }
"Store paketi işladi"
