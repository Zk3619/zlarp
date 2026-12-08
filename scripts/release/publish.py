#!/usr/bin/env python3
"""Validate and upload zlarp packages; publish only with --publish (Python 3.10+)."""

import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import urllib.error
import urllib.parse
import urllib.request
import zipfile


def sha256(stream):
    digest = hashlib.sha256()
    for chunk in iter(lambda: stream.read(1024 * 1024), b""):
        digest.update(chunk)
    return digest.hexdigest()


def require(condition, message):
    if not condition:
        raise ValueError(message)


def package_stem(version, gpu="nvidia"):
    require(gpu in ("", "nvidia", "amd"), "GPU must be nvidia, amd, or empty")
    suffix = f"-{gpu}" if gpu else ""
    return f"zlarp-v{version}-windows{suffix}"


def resolve_notes_path(root, version, notes_file=None):
    if notes_file is not None:
        require(notes_file.is_file(), f"Release notes not found: {notes_file}")
        return notes_file
    candidate = Path(root) / "docs" / "changelog" / f"v{version}.md"
    return candidate if candidate.is_file() else None


def validate_packages(directory, version, gpu="nvidia"):
    prefix = package_stem(version, gpu) + "-"
    paths = [directory / (prefix + suffix) for suffix in
             ("FULL.zip", "UPDATE.zip", "Both-SHA256SUMS.txt")]
    for path in paths:
        require(path.is_file(), f"Missing package: {path}")
    checksums = {}
    for line in paths[2].read_text(encoding="utf-8-sig").splitlines():
        match = re.fullmatch(r"([0-9a-fA-F]{64})\s+(.+)", line)
        require(match is not None, "Invalid checksum file")
        digest, name = match.groups()
        require(name not in checksums, f"Duplicate checksum: {name}")
        checksums[name] = digest.lower()
    require(set(checksums) == {p.name for p in paths[:2]}, "Unexpected checksum entries")
    manifests = []
    digests = {}
    for path in paths:
        with path.open("rb") as stream:
            digests[path.name] = sha256(stream)
        if path.suffix != ".zip":
            continue
        require(digests[path.name] == checksums[path.name], f"Checksum mismatch: {path.name}")
        kind = "FULL" if path == paths[0] else "UPDATE"
        with zipfile.ZipFile(path) as archive:
            names = archive.namelist()
            require(len(names) == len(set(names)), f"Duplicate ZIP entries: {path.name}")
            require(archive.testzip() is None, f"ZIP CRC failure: {path.name}")
            manifest = json.loads(archive.read("Larp/release-manifest.json"))
            require(manifest["product"] == "zlarp" and manifest["version"] == version
                    and manifest["package"] == kind and manifest["dirty"] is False,
                    f"Unexpected or dirty manifest: {path.name}")
            if gpu:
                require(manifest.get("gpu") == gpu, f"Unexpected GPU label: {path.name}")
            else:
                require(not manifest.get("gpu"), f"Unexpected GPU label: {path.name}")
            require(re.fullmatch(r"[0-9a-f]{40}", manifest["commit"]) is not None,
                    "Invalid source commit")
            records = manifest["files"]
            require(len({r["path"] for r in records}) == len(records), "Duplicate manifest entries")
            for record in records:
                with archive.open(record["path"]) as stream:
                    require(sha256(stream) == record["sha256"], f"Manifest mismatch: {record['path']}")
                require(archive.getinfo(record["path"]).file_size == record["bytes"],
                        f"Manifest size mismatch: {record['path']}")
            require(any(r["path"] == "Larp/bin/larp.exe" and
                        r["sha256"] == manifest["executable_sha256"] for r in records),
                    "Executable missing from manifest")
            if kind == "UPDATE":
                require("Larp/options.ini" not in names, "UPDATE must preserve user options.ini")
            manifests.append(manifest)
        print(f"Verified: {path.name}", flush=True)
    require(manifests[0]["commit"] == manifests[1]["commit"], "Package source commits differ")
    shared = {r["path"]: r["sha256"] for r in manifests[0]["files"]}
    require(all(shared.get(r["path"]) == r["sha256"] for r in manifests[1]["files"]),
            "FULL and UPDATE shared files differ")
    return paths, digests, manifests[0]["commit"]


def get_token(root):
    token = os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN")
    if token:
        return token
    result = subprocess.run(["git", "credential", "fill"], cwd=root,
                            input="protocol=https\nhost=github.com\n\n",
                            text=True, capture_output=True)
    values = dict(line.split("=", 1) for line in result.stdout.splitlines() if "=" in line)
    require(result.returncode == 0 and values.get("password"),
            "Authenticate Git for github.com or set GH_TOKEN/GITHUB_TOKEN with contents:write access")
    return values["password"]


class Upload(io.BufferedReader):
    def __init__(self, path):
        super().__init__(path.open("rb"))
        self.size = path.stat().st_size
        self.sent = 0
        self.reported = -1

    def read(self, size=-1):
        chunk = super().read(size)
        self.sent += len(chunk)
        progress = self.sent // (5 * 1024 * 1024)
        if progress != self.reported:
            print(f"Upload: {self.sent // 1024 // 1024}/{self.size // 1024 // 1024} MiB", flush=True)
            self.reported = progress
        return chunk


class GitHub:
    def __init__(self, repo, token, direct=False):
        self.base = f"https://api.github.com/repos/{repo}"
        self.headers = {"Authorization": "Bearer " + token,
                        "Accept": "application/vnd.github+json", "User-Agent": "zlarp-release",
                        "X-GitHub-Api-Version": "2022-11-28"}
        self.opener = (urllib.request.build_opener(urllib.request.ProxyHandler({})) if direct
                       else urllib.request.build_opener())

    def request(self, path, method="GET", data=None):
        url = path if path.startswith("https://") else self.base + path
        parsed = urllib.parse.urlparse(url)
        require(parsed.scheme == "https" and parsed.hostname in
                ("api.github.com", "uploads.github.com"), "Unexpected GitHub API host")
        headers = dict(self.headers)
        if isinstance(data, Upload):
            headers.update({"Content-Type": "application/octet-stream", "Content-Length": str(data.size)})
            body = data
        else:
            headers["Content-Type"] = "application/json"
            body = json.dumps(data).encode("utf-8") if data is not None else None
        request = urllib.request.Request(url, data=body, headers=headers, method=method)
        try:
            with self.opener.open(request, timeout=240) as response:
                return json.load(response) if response.status != 204 else None
        except urllib.error.HTTPError as error:
            detail = error.read().decode("utf-8", "replace")
            try:
                message = json.loads(detail).get("message", detail)
            except json.JSONDecodeError:
                message = detail or error.reason
            raise ValueError(f"GitHub API {error.code} {method} {parsed.path}: {message}") from error

    def assets(self, release_id):
        result = []
        page = 1
        while True:
            batch = self.request(f"/releases/{release_id}/assets?per_page=100&page={page}")
            result.extend(batch)
            if len(batch) < 100:
                return result
            page += 1


def asset_matches(asset, path, digest):
    return (asset["state"] == "uploaded" and asset["size"] == path.stat().st_size
            and asset.get("digest") == "sha256:" + digest)


def publish(client, version, paths, digests, commit, publish_now=False, notes=None, gpu="nvidia"):
    tag = "v" + version
    channel = "-" in version
    try:
        ref = client.request("/git/ref/tags/" + tag)
    except ValueError as error:
        if " 404 " not in str(error):
            raise
        raise ValueError(
            f"Remote tag {tag} is missing; push it to package source {commit} before uploading"
        ) from error
    obj = ref["object"]
    while obj["type"] == "tag":
        obj = client.request("/git/tags/" + obj["sha"])["object"]
    require(obj["type"] == "commit" and obj["sha"] == commit,
            f"{tag} does not point to package source {commit}; refusing to move an existing tag")
    # List releases because the tag endpoint can omit drafts for some token types.
    release = None
    page = 1
    while True:
        batch = client.request(f"/releases?per_page=100&page={page}")
        release = next((r for r in batch if r["tag_name"] == tag), None)
        if release or len(batch) < 100:
            break
        page += 1
    if release is None:
        release = client.request("/releases", "POST", {
            "tag_name": tag, "target_commitish": commit, "name": "ZLarp " + tag,
            "draft": True, "prerelease": channel})
    release_path = "/releases/" + str(release["id"])
    assets = client.assets(release["id"])
    for path in paths:
        existing = next((a for a in assets if a["name"] == path.name), None)
        if existing and asset_matches(existing, path, digests[path.name]):
            print(f"Already verified, skipping: {path.name}", flush=True)
            continue
        require(release["draft"], "Published release differs; refusing to modify its assets")
        if existing:
            require(existing["state"] == "starter", f"Existing asset differs: {path.name}")
            client.request("/releases/assets/" + str(existing["id"]), "DELETE")
        url = release["upload_url"].split("{")[0] + "?name=" + urllib.parse.quote(path.name)
        print(f"Uploading: {path.name}", flush=True)
        with Upload(path) as stream:
            uploaded = client.request(url, "POST", stream)
        require(asset_matches(uploaded, path, digests[path.name]), "Uploaded size/digest mismatch")
    actual = client.assets(release["id"])
    for path in paths:
        require(any(a["name"] == path.name and asset_matches(a, path, digests[path.name])
                    for a in actual), f"Remote verification failed: {path.name}")
    if publish_now and release["draft"]:
        label = {"nvidia": "NVIDIA", "amd": "AMD"}.get(gpu, "")
        platform = f"Windows / {label}" if label else "Windows"
        body = notes if notes is not None else release.get("body") or (
            f"zlarp {version} · {platform}\n\n"
            "FULL.zip: first installation. UPDATE.zip: existing complete installation.\n"
            "SHA256SUMS.txt: package checksums.\n\nSource commit: " + commit)
        release = client.request(release_path, "PATCH", {
            "body": body, "draft": False, "prerelease": channel,
            "make_latest": "false" if channel else "true"})
        require(not release["draft"], "Release remained a draft")
    print(("Draft ready: " if release["draft"] else "Published: ") + release["html_url"], flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--version", required=True, help="Package version, e.g. 0.0.1 or 1.2.6-rc.1")
    parser.add_argument("--gpu", default="nvidia",
                        help="GPU filename label: nvidia (default), amd, or none to omit")
    parser.add_argument("--repo", default="Zk3619/zlarp", help="GitHub owner/repository")
    root = Path(__file__).resolve().parents[2]
    parser.add_argument("--dist", type=Path, default=root / "dist")
    parser.add_argument("--check", action="store_true", help="Validate local packages only; no network or auth")
    parser.add_argument("--publish", action="store_true", help="Publish after all three assets are verified")
    parser.add_argument("--direct", action="store_true", help="Bypass system/environment proxies")
    parser.add_argument("--notes-file", type=Path,
                        help="UTF-8 release notes (default: docs/changelog/vVERSION.md when present)")
    args = parser.parse_args()
    require(re.fullmatch(r"v?(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-[0-9A-Za-z]+([.-][0-9A-Za-z]+)*)?", args.version),
            "Invalid version")
    require(re.fullmatch(r"[\w.-]+/[\w.-]+", args.repo), "Invalid owner/repository")
    version = args.version.removeprefix("v")
    gpu = "" if args.gpu.lower() in ("", "none", "omit") else args.gpu.lower()
    require(gpu in ("", "nvidia", "amd"), "GPU must be nvidia, amd, or none")
    paths, digests, commit = validate_packages(args.dist.resolve(), version, gpu)
    print("Package source: " + commit, flush=True)
    if args.check:
        return
    notes_path = resolve_notes_path(root, version, args.notes_file)
    if notes_path is not None:
        print("Release notes: " + str(notes_path), flush=True)
    notes = notes_path.read_text(encoding="utf-8-sig") if notes_path is not None else None
    publish(GitHub(args.repo, get_token(root), args.direct), version, paths, digests, commit,
            args.publish, notes, gpu)


if __name__ == "__main__":
    try:
        main()
    except KeyboardInterrupt:
        sys.exit("Upload interrupted. Rerun the same command to skip completed assets.")
    except (OSError, ValueError, KeyError, zipfile.BadZipFile, subprocess.SubprocessError) as error:
        sys.exit(f"Release failed: {error}. Rerun after fixing the issue; completed assets are preserved.")
