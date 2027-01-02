# Prepares the secrets that testflight.yml signs the iPhone app with. No Mac needed. Run mac-signing.ps1 first: its key also sends the app to Apple.
# Run it, do what it asks on Apple's site, and run it again until it says it is done.
# The private key stays in ~\.keepskip-signing. Nothing secret is printed.
param(
  [string]$Repo = 'kwanuph/Keepskip',
  [string]$App = 'co.antimeridian.keepskip',
  [string]$Folder = (Join-Path $HOME '.keepskip-signing'),
  [string]$Downloads = (New-Object -ComObject Shell.Application).NameSpace('shell:Downloads').Self.Path
)
$ErrorActionPreference = 'Stop'

$ssl = (Get-Command openssl -ErrorAction SilentlyContinue).Source
if (-not $ssl) {
  $git = Get-Command git -ErrorAction SilentlyContinue
  if ($git) { $ssl = 'usr\bin', 'ucrt64\bin', 'mingw64\bin' | ForEach-Object { Join-Path (Split-Path (Split-Path $git.Source)) "$_\openssl.exe" } | Where-Object { Test-Path $_ } | Select-Object -First 1 }
}
if (-not $ssl) { throw 'openssl was not found. It comes with Git for Windows.' }
function Invoke-Ssl {
  $out = & { $ErrorActionPreference = 'Continue'; & $ssl @args 2>$null } @args
  if ($LASTEXITCODE) { throw "openssl $($args[0]) failed" }
  $out -join "`n"
}

$key = Join-Path $Folder 'distribution.key'
$request = Join-Path $Folder 'Keepskip-iPhone.certSigningRequest'
if (-not (Test-Path $key)) {
  New-Item -ItemType Directory -Force $Folder | Out-Null
  Invoke-Ssl genpkey -quiet -algorithm RSA -pkeyopt rsa_keygen_bits:2048 -out $key | Out-Null
}
if (-not (Test-Path $request)) { Invoke-Ssl req -new -sha256 -key $key -subj '/CN=Keepskip iPhone' -out $request | Out-Null }

# The certificate that belongs to our key
$public = Invoke-Ssl pkey -in $key -pubout
$cert = Join-Path $Folder 'distribution.cer'
if (-not (Test-Path $cert)) {
  foreach ($f in Get-ChildItem $Downloads -Filter *.cer | Sort-Object LastWriteTime -Descending) {
    $theirs = & { $ErrorActionPreference = 'Continue'; & $ssl x509 -in $f.FullName -noout -pubkey 2>$null }
    if (($theirs -join "`n") -ne $public) { continue }
    if ((Invoke-Ssl x509 -in $f.FullName -noout -subject) -notmatch 'Apple Distribution') { Write-Host "$($f.Name) is another kind of certificate. Choose Apple Distribution."; continue }
    Copy-Item $f.FullName $cert
    break
  }
}
if (-not (Test-Path $cert)) {
  Write-Host "`nStep 1 of 2: the certificate"
  Write-Host '  Open https://developer.apple.com/account/resources/certificates/add'
  Write-Host '  Choose Apple Distribution and upload this file:'
  Write-Host "  $request"
  Write-Host "  Download the certificate to $Downloads and run this again."
  return
}

# The profile that lets this certificate sign this app for App Store Connect
$ours = [Convert]::ToBase64String([Security.Cryptography.X509Certificates.X509Certificate2]::new($cert).RawData)
$plist = Join-Path $Folder 'profile.plist'
function Test-Profile([string]$Path) {
  try {
    Invoke-Ssl smime -verify -noverify -inform der -in $Path -out $plist | Out-Null
    $d = ([xml][IO.File]::ReadAllText($plist)).plist.dict
  } catch { return 'it cannot be read' } finally { Remove-Item $plist -ErrorAction SilentlyContinue }
  $v = @{}
  $nodes = @($d.ChildNodes | Where-Object { $_.NodeType -eq 'Element' })
  for ($i = 0; $i -lt $nodes.Count; $i += 2) { $v[$nodes[$i].InnerText] = $nodes[$i + 1] }
  $id = ($v['Entitlements'].ChildNodes | Where-Object { $_.InnerText -eq 'application-identifier' }).NextSibling.InnerText
  if ($id -notlike "*.$App") { return "it is for $id" }
  if ($v['ProvisionedDevices'] -or $v['ProvisionsAllDevices']) { return 'it is not an App Store Connect profile' }
  if (@($v['DeveloperCertificates'].data | ForEach-Object { $_ -replace '\s' }) -notcontains $ours) { return 'it belongs to another certificate' }
  if ([datetime]$v['ExpirationDate'].InnerText -lt (Get-Date).AddDays(30)) { return 'it expires within a month' }
}
$profile1 = Join-Path $Folder 'Keepskip.mobileprovision'
if ((Test-Path $profile1) -and (Test-Profile $profile1)) { Remove-Item $profile1 }
if (-not (Test-Path $profile1)) {
  foreach ($f in Get-ChildItem $Downloads -Filter *.mobileprovision | Sort-Object LastWriteTime -Descending) {
    $why = Test-Profile $f.FullName
    if ($why) { Write-Host "$($f.Name) was left out: $why"; continue }
    Copy-Item $f.FullName $profile1
    break
  }
}
if (-not (Test-Path $profile1)) {
  Write-Host "`nStep 2 of 2: the profile"
  Write-Host "  If $App isn't in the list yet, add it at https://developer.apple.com/account/resources/identifiers/add/bundleId"
  Write-Host '  Open https://developer.apple.com/account/resources/profiles/add'
  Write-Host "  Under Distribution choose App Store Connect, then $App and the certificate from step 1."
  Write-Host "  Download the profile to $Downloads and run this again."
  return
}

$bytes = New-Object byte[] 24
[Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($bytes)
$env:KEEPSKIP_P12 = [BitConverter]::ToString($bytes) -replace '-'
$p12 = Join-Path $Folder 'upload.p12'
$list = Join-Path $Folder 'upload.env'
try {
  Invoke-Ssl pkcs12 -export -inkey $key -in $cert -name Keepskip -passout env:KEEPSKIP_P12 -out $p12 | Out-Null
  [IO.File]::WriteAllLines($list, [string[]]@(
      "IOS_CERTIFICATE=$([Convert]::ToBase64String([IO.File]::ReadAllBytes($p12)))"
      "IOS_CERTIFICATE_PASSWORD=$env:KEEPSKIP_P12"
      "IOS_MOBILE_PROVISION=$([Convert]::ToBase64String([IO.File]::ReadAllBytes($profile1)))"
    ))
  gh secret set -R $Repo -f $list
  if ($LASTEXITCODE) { throw 'GitHub did not take the secrets. Run "gh auth status" to check the sign-in.' }
} finally {
  Remove-Item $p12, $list -ErrorAction SilentlyContinue
  $env:KEEPSKIP_P12 = $null
}
Write-Host "`nDone. The next push to the testflight branch signs the app and sends it to TestFlight."
Write-Host "Keep a backup of $Folder somewhere safe and private."
