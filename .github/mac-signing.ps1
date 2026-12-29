# Prepares the secrets that mac.yml signs and notarizes the Mac app with. No Mac needed.
# Run it, do what it asks on Apple's site, and run it again until it says it is done.
# The private key stays in ~\.keepskip-signing. Nothing secret is printed.
param(
  [string]$Repo = 'kwanuph/Keepskip',
  [string]$Folder = (Join-Path $HOME '.keepskip-signing'),
  [string]$Downloads = (New-Object -ComObject Shell.Application).NameSpace('shell:Downloads').Self.Path,
  [string]$Issuer
)
$ErrorActionPreference = 'Stop'

$ssl = (Get-Command openssl -ErrorAction SilentlyContinue).Source
if (-not $ssl) {
  $git = Get-Command git -ErrorAction SilentlyContinue
  if ($git) { $ssl = 'usr\bin', 'ucrt64\bin', 'mingw64\bin' | ForEach-Object { Join-Path (Split-Path (Split-Path $git.Source)) "$_\openssl.exe" } | Where-Object { Test-Path $_ } | Select-Object -First 1 }
}
if (-not $ssl) { throw 'openssl was not found. It comes with Git for Windows.' }
function Invoke-Ssl {
  $out = & $ssl @args
  if ($LASTEXITCODE) { throw "openssl $($args[0]) failed" }
  $out -join "`n"
}

$key = Join-Path $Folder 'developer-id.key'
$request = Join-Path $Folder 'Keepskip.certSigningRequest'
if (-not (Test-Path $key)) {
  New-Item -ItemType Directory -Force $Folder | Out-Null
  Invoke-Ssl genpkey -quiet -algorithm RSA -pkeyopt rsa_keygen_bits:2048 -out $key | Out-Null
}
if (-not (Test-Path $request)) { Invoke-Ssl req -new -sha256 -key $key -subj '/CN=Keepskip' -out $request | Out-Null }

# The certificate that belongs to our key
$public = Invoke-Ssl pkey -in $key -pubout
$cert = Join-Path $Folder 'developer-id.cer'
if (-not (Test-Path $cert)) {
  foreach ($f in Get-ChildItem $Downloads -Filter *.cer | Sort-Object LastWriteTime -Descending) {
    $theirs = & { $ErrorActionPreference = 'Continue'; & $ssl x509 -in $f.FullName -noout -pubkey 2>$null }
    if (($theirs -join "`n") -ne $public) { continue }
    $name = Invoke-Ssl x509 -in $f.FullName -noout -subject
    if ($name -notmatch 'Developer ID Application') { Write-Host "$($f.Name) is another kind of certificate. Choose Developer ID Application."; continue }
    & $ssl x509 -in $f.FullName -noout -checkend 31536000 | Out-Null
    if ($LASTEXITCODE) { Write-Host "$($f.Name) expires within a year. Make another one and choose G2 Sub-CA."; continue }
    Copy-Item $f.FullName $cert
    break
  }
}
if (-not (Test-Path $cert)) {
  Write-Host "`nStep 1 of 2: the certificate"
  Write-Host '  Open https://developer.apple.com/account/resources/certificates/add'
  Write-Host '  Choose Developer ID Application (and G2 Sub-CA if it asks), and upload this file:'
  Write-Host "  $request"
  Write-Host "  Download the certificate to $Downloads and run this again."
  return
}

# The key that notarizes
$p8 = Get-ChildItem $Folder -Filter AuthKey_*.p8 | Select-Object -First 1
if (-not $p8) {
  # Only one from after the first run, so that another app's key is left alone
  $since = (Get-Item $key).CreationTime
  $p8 = Get-ChildItem $Downloads -Filter AuthKey_*.p8 | Where-Object { $_.BaseName -match '^AuthKey_[A-Z0-9]+$' -and $_.LastWriteTime -gt $since } | Sort-Object LastWriteTime -Descending | Select-Object -First 1
  if ($p8) { $p8 = Move-Item $p8.FullName $Folder -PassThru; Write-Host "Moved $($p8.Name) to $Folder" }
}
if (-not $p8) {
  Write-Host "`nStep 2 of 2: the notarization key"
  Write-Host '  Open https://appstoreconnect.apple.com/access/integrations/api'
  Write-Host '  Under Team Keys, make a key with Developer access and copy the Issuer ID.'
  Write-Host "  Download the key to $Downloads and run this again. Apple lets you download it only once."
  return
}
while ($Issuer -notmatch '^[0-9a-fA-F]{8}(-[0-9a-fA-F]{4}){3}-[0-9a-fA-F]{12}$') { $Issuer = (Read-Host 'Issuer ID').Trim() }

$bytes = New-Object byte[] 24
[Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($bytes)
$env:KEEPSKIP_P12 = [BitConverter]::ToString($bytes) -replace '-'
$p12 = Join-Path $Folder 'upload.p12'
$list = Join-Path $Folder 'upload.env'
try {
  Invoke-Ssl pkcs12 -export -inkey $key -in $cert -name Keepskip -passout env:KEEPSKIP_P12 -out $p12 | Out-Null
  [IO.File]::WriteAllLines($list, [string[]]@(
      "APPLE_CERTIFICATE=$([Convert]::ToBase64String([IO.File]::ReadAllBytes($p12)))"
      "APPLE_CERTIFICATE_PASSWORD=$env:KEEPSKIP_P12"
      "APPLE_API_KEY=$($p8.BaseName -replace '^AuthKey_')"
      "APPLE_API_ISSUER=$Issuer"
      "APPLE_API_KEY_P8=$([Convert]::ToBase64String([IO.File]::ReadAllBytes($p8.FullName)))"
    ))
  gh secret set -R $Repo -f $list
  if ($LASTEXITCODE) { throw 'GitHub did not take the secrets. Run "gh auth status" to check the sign-in.' }
} finally {
  Remove-Item $p12, $list -ErrorAction SilentlyContinue
  $env:KEEPSKIP_P12 = $null
}
Write-Host "`nDone. The next run of the mac workflow signs and notarizes the app."
Write-Host "Keep a backup of $Folder somewhere safe and private."
