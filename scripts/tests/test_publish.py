"""Offline release validation and upload recovery tests."""
import hashlib
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
import zipfile

SPEC = importlib.util.spec_from_file_location("publish", Path(__file__).parents[1] / "release/publish.py")
publish = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(publish)
COMMIT = "a" * 40


class ReleaseTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.directory = Path(self.temp.name)
        self.paths = []
        for kind in ("FULL", "UPDATE"):
            path = self.directory / f"zlarp-v0.0.1-windows-nvidia-{kind}.zip"
            content = b"test executable"
            digest = hashlib.sha256(content).hexdigest()
            manifest = {"product": "zlarp", "version": "0.0.1", "package": kind,
                        "gpu": "nvidia", "dirty": False, "commit": COMMIT,
                        "executable_sha256": digest,
                        "files": [{"path": "Larp/bin/larp.exe", "bytes": len(content), "sha256": digest}]}
            with zipfile.ZipFile(path, "w") as archive:
                archive.writestr("Larp/bin/larp.exe", content)
                archive.writestr("Larp/release-manifest.json", json.dumps(manifest))
            self.paths.append(path)
        self.sums = self.directory / "zlarp-v0.0.1-windows-nvidia-Both-SHA256SUMS.txt"
        self.write_sums()

    def write_sums(self):
        self.sums.write_text("".join(hashlib.sha256(p.read_bytes()).hexdigest() + "  " + p.name + "\n"
                                     for p in self.paths), encoding="utf-8")

    def rewrite_manifest(self, **changes):
        path = self.paths[1]
        with zipfile.ZipFile(path) as archive:
            entries = {name: archive.read(name) for name in archive.namelist()}
        manifest = json.loads(entries["Larp/release-manifest.json"])
        manifest.update(changes)
        entries["Larp/release-manifest.json"] = json.dumps(manifest)
        with zipfile.ZipFile(path, "w") as archive:
            for name, content in entries.items():
                archive.writestr(name, content)
        self.write_sums()

    def test_package_stem_gpu_variants(self):
        self.assertEqual(publish.package_stem("1.2.6-rc.1", "nvidia"),
                         "zlarp-v1.2.6-rc.1-windows-nvidia")
        self.assertEqual(publish.package_stem("1.2.6-rc.1", "amd"),
                         "zlarp-v1.2.6-rc.1-windows-amd")
        self.assertEqual(publish.package_stem("1.2.6-rc.1", ""),
                         "zlarp-v1.2.6-rc.1-windows")

    def test_resolve_notes_path_defaults_to_changelog(self):
        root = Path(self.temp.name)
        changelog = root / "docs" / "changelog"
        changelog.mkdir(parents=True)
        notes = changelog / "v0.0.2.md"
        notes.write_text("zlarp 0.0.2 notes", encoding="utf-8")
        self.assertEqual(publish.resolve_notes_path(root, "0.0.2"), notes)
        self.assertIsNone(publish.resolve_notes_path(root, "0.0.3"))
        explicit = root / "custom.md"
        explicit.write_text("custom", encoding="utf-8")
        self.assertEqual(publish.resolve_notes_path(root, "0.0.2", explicit), explicit)

    def test_valid_packages_ignore_unrelated_files(self):
        (self.directory / "unrelated.zip").write_bytes(b"unrelated")
        paths, digests, commit = publish.validate_packages(self.directory, "0.0.1")
        self.assertEqual(commit, COMMIT)
        self.assertEqual(len(paths), 3)
        self.assertEqual(len(digests), 3)

    def test_corrupted_zip_rejected_before_upload(self):
        with self.paths[0].open("ab") as stream:
            stream.write(b"changed")
        with self.assertRaisesRegex(ValueError, "Checksum mismatch"):
            publish.validate_packages(self.directory, "0.0.1")

    def test_dirty_package_rejected(self):
        self.rewrite_manifest(dirty=True)
        with self.assertRaisesRegex(ValueError, "dirty manifest"):
            publish.validate_packages(self.directory, "0.0.1")

    def test_different_source_commits_rejected(self):
        self.rewrite_manifest(commit="b" * 40)
        with self.assertRaisesRegex(ValueError, "source commits differ"):
            publish.validate_packages(self.directory, "0.0.1")

    def client(self, mismatched=False, starter=False, tag_commit=COMMIT):
        paths, digests, _ = publish.validate_packages(self.directory, "0.0.1")
        class FakeGitHub:
            def __init__(self):
                self.calls = []
                self.release = {"id": 1, "draft": True, "tag_name": "v0.0.1", "body": "existing notes",
                                "html_url": "https://github.com/example/repo/releases/1",
                                "upload_url": "https://uploads.github.com/test{?name}"}
                self.items = [{"id": i + 2, "name": p.name, "state": "uploaded", "size": p.stat().st_size,
                               "digest": "sha256:" + digests[p.name]} for i, p in enumerate(paths)]
                if mismatched:
                    self.items[0]["digest"] = "sha256:" + "0" * 64
                if starter:
                    self.items[0].update(state="starter", size=0, digest=None)

            def assets(self, release_id):
                return list(self.items)

            def request(self, path, method="GET", data=None):
                self.calls.append((method, path, data))
                if path.startswith("/git/ref/"):
                    return {"object": {"type": "commit", "sha": tag_commit}}
                if path.startswith("/releases?"):
                    return [self.release]
                if method == "DELETE":
                    self.items.pop(0)
                elif method == "POST":
                    p = paths[0]
                    item = {"id": 99, "name": p.name, "state": "uploaded", "size": p.stat().st_size,
                            "digest": "sha256:" + digests[p.name]}
                    self.items.append(item)
                    return item
                elif method == "PATCH":
                    self.release.update(data)
                    return self.release
                else:
                    raise AssertionError(path)
        return FakeGitHub(), paths, digests

    def test_default_skips_completed_assets_and_keeps_draft(self):
        client, paths, digests = self.client()
        publish.publish(client, "0.0.1", paths, digests, COMMIT)
        self.assertTrue(client.release["draft"])
        self.assertTrue(all(call[0] == "GET" for call in client.calls))

    def test_publish_preserves_notes_after_verification(self):
        client, paths, digests = self.client()
        publish.publish(client, "0.0.1", paths, digests, COMMIT, publish_now=True)
        self.assertFalse(client.release["draft"])
        self.assertEqual(client.release["body"], "existing notes")

    def test_differing_completed_asset_is_not_replaced(self):
        client, paths, digests = self.client(mismatched=True)
        with self.assertRaisesRegex(ValueError, "Existing asset differs"):
            publish.publish(client, "0.0.1", paths, digests, COMMIT, publish_now=True)
        self.assertTrue(all(call[0] == "GET" for call in client.calls))

    def test_starter_asset_is_retried_without_publishing(self):
        client, paths, digests = self.client(starter=True)
        publish.publish(client, "0.0.1", paths, digests, COMMIT)
        self.assertTrue(client.release["draft"])
        self.assertEqual([c[0] for c in client.calls], ["GET", "GET", "DELETE", "POST"])

    def test_tag_mismatch_does_not_mutate_release(self):
        client, paths, digests = self.client(tag_commit="b" * 40)
        with self.assertRaisesRegex(ValueError, "does not point"):
            publish.publish(client, "0.0.1", paths, digests, COMMIT)
        self.assertEqual(len(client.calls), 1)


if __name__ == "__main__":
    unittest.main()
