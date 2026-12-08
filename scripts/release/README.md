# Uploading a zlarp GitHub release

Requires Python 3.10+ (standard library only) and Git. Run from the repository root.
Authenticate Git for `github.com`, or supply `GH_TOKEN` / `GITHUB_TOKEN` through the
environment with write access to repository contents. The script never stores tokens
in files or passes them in command-line arguments.

## Continue v0.0.1 on another device

The code and `v0.0.1` tag have already been pushed to `Zk3619/zlarp`.
The release is still a draft. Pull the latest `main`, then copy these **existing**
files from this device's `dist/` to the new checkout's `dist/`:

- `zlarp-v0.0.1-windows-nvidia-FULL.zip`
- `zlarp-v0.0.1-windows-nvidia-UPDATE.zip`
- `zlarp-v0.0.1-windows-nvidia-Both-SHA256SUMS.txt`

`dist/` and its backup directories are ignored by Git. Copy only the three files
above; no compilation or repackaging is required. Their manifest source commit is
`c6e7d830b8450aff99856f3a36740a4cce60e54a`, which must match `v0.0.1`.
The publishing script can come from a newer commit; it checks the package's source
against the remote tag, rather than requiring the checkout HEAD to match.

```powershell
# Offline verification; no authentication or network requests.
python scripts/release/publish.py --version 0.0.1 --check

# Upload and verify all three files, leaving the release as a draft.
python scripts/release/publish.py --version 0.0.1

# Upload any missing files, verify them, then publish the release as Latest.
# Notes default to docs/changelog/v0.0.1.md when that file exists; override with --notes-file.
python scripts/release/publish.py --version 0.0.1 --publish
```

Use `--direct` to bypass system/environment proxies if direct connectivity is faster.
Use `--dist D:\release-files` to read files from another directory, `--gpu nvidia|amd|none`
to match the package filename label (default `nvidia`), or `--repo owner/repo` to select
another repository. Pass the full package version including any `-rc.n` suffix. When
`--notes-file` is omitted, the script uses `docs/changelog/vVERSION.md` if present
(so `0.0.2` picks up `docs/changelog/v0.0.2.md`); otherwise it keeps draft notes or a
short default body. The selected repository must already contain the tag pointing to
the package source commit; the script never moves a tag. Versions with a prerelease
suffix publish as GitHub prereleases and are not marked Latest.

## Interrupted uploads

Press Ctrl+C to stop, then rerun the same command on the new network. Completed
assets are skipped only when GitHub reports the expected size and SHA-256 digest.
An interrupted individual file restarts from the beginning (GitHub's release asset
API does not provide byte-range upload resumption). Failed `starter` assets in a
draft are removed before retrying. Differing completed assets cause an error and
are retained. Published releases are only accepted if all expected assets already
match; their attachments are never replaced by this script.

Without `--notes-file` and without a matching `docs/changelog/vVERSION.md`, publishing
preserves existing draft notes, or uses a short download description if the draft is
empty. Package CRCs, manifest hashes, clean source status, shared FULL/UPDATE files
and the tag's commit are checked before publication. Unrelated files and `*-bak`
directories in `dist/` are never uploaded.

For future versions, build and package using `scripts/build/build.ps1` and
`scripts/release/package.ps1 -Version X.Y.Z`, then push the matching source tag before
uploading. Keep the build outputs aligned with that source commit.

Offline script regression tests:

```powershell
python -m unittest discover -s scripts/tests -p test_publish.py
```
