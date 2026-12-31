# Appel Client updates

The launcher checks this repository's `update.json` silently at startup:

`https://raw.githubusercontent.com/AppeledMC/appel-client/main/update.json`

For each release:

1. Build the launcher with `npm run tauri build`.
2. Upload the Windows installer or portable EXE to a GitHub Release.
3. Calculate the SHA-256 of the exact file being distributed:

   ```powershell
   Get-FileHash .\appel-client_0.1.0_x64-setup.exe -Algorithm SHA256
   ```

4. Update `update.json` with the new version, download URL, and hash.
5. Commit `update.json` to the `main` branch.

The launcher downloads only HTTPS URLs and verifies the SHA-256 before replacing itself.
