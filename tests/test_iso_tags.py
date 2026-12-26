import hashlib
import json
from datetime import date
from pathlib import Path
from unittest.mock import patch
import tempfile
import unittest

from tools import iso_tags as tags


class IsoTagsTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.sha = "a"*40
        self.version = "v0.0.2-alpha.1"
        for arch, jobs in tags.BOOTS.items():
            body = arch.encode()
            digest = hashlib.sha256(body).hexdigest()
            target = self.root / ("linwin-livecd-" + arch)
            target.mkdir()
            (target / "livecd.iso").write_bytes(body)
            meta = self.root / ("linwin-firmware-metadata-" + arch) / "final"
            meta.mkdir(parents=True)
            (meta / "build.json").write_text(json.dumps({
                "sha256": digest, "arch": "x86" if arch == "i386" else "x64"}))
            for job in jobs:
                p = self.root / job / "evidence"
                p.mkdir(parents=True)
                args = ["-cdrom", "livecd.iso", "-nic", "none"]
                if "uefi" in job:
                    args.append("OVMF_CODE")
                (p.parent / "image-sha256.txt").write_text(digest + "  livecd.iso\n")
                (p / "result.json").write_text(json.dumps({
                    "args": args, "passed": True, "sha256": digest,
                    "stages": [[k, i+1] for i, k in enumerate(tags.STAGES)]}))
                for k in tags.STAGES:
                    (p / (k+".png")).write_bytes(b"\x89PNG\r\n\x1a\n")

    def test_new_and_existing_main_prereleases(self):
        with patch.object(tags, "git", return_value="") as git:
            self.assertEqual(tags.channel_for_push(self.version), "both")
            git.assert_called_once_with("ls-remote", "--refs", "--tags", "origin",
                                        "refs/tags/" + self.version)
            git.return_value = self.sha + "\trefs/tags/" + self.version
            self.assertEqual(tags.channel_for_push(self.version), "nightly")

    def test_push_cannot_auto_release_stable_or_inject_outputs(self):
        with patch.object(tags, "git") as git:
            self.assertEqual(tags.channel_for_push("v1.0.0"), "nightly")
            for version in ("", "nightly", "v0.3.0-beta.1\nchannel=both"):
                with self.assertRaises(ValueError):
                    tags.channel_for_push(version)
            git.assert_not_called()

    def test_channels(self):
        report = tags.verify(self.root, self.sha, self.version)
        self.assertEqual(set(report["images"]), {"x64", "x86"})
        self.assertEqual(tags.plan("both", self.version, self.sha, date(2026, 12, 26)),
                         {"nightly": "nightly-2026-12-26-aaaaaaaaaaaa", "release": self.version})
        for v in ("", "nightly", "v1.2", "v01.0.0", "v1.0.0;echo", "v1.0.0-rc.0"):
            with self.assertRaises(ValueError):
                tags.plan("release", v, self.sha, date.today())

    def test_changed_bytes(self):
        (self.root/"linwin-livecd-i386/livecd.iso").write_bytes(b"other")
        with self.assertRaises(ValueError):
            tags.verify(self.root, self.sha, self.version)

    def test_incomplete_uefi(self):
        (self.root/"linwin-uefi-diagnostics-amd64/evidence/files.png").unlink()
        with self.assertRaises(FileNotFoundError):
            tags.verify(self.root, self.sha, self.version)

    def test_no_stable_tag_from_graphics_alone(self):
        with self.assertRaises(FileNotFoundError):
            tags.verify(self.root, self.sha, "v1.0.0", self.root)

    def test_stale_desktop_result(self):
        path = self.root/"linwin-livecd-serial-amd64/evidence/result.json"
        data = json.loads(path.read_text())
        for field, value in (("passed", False), ("sha256", "0"*64), ("stages", [["locale", 1]])):
            path.write_text(json.dumps({**data, field: value}))
            with self.assertRaises(ValueError):
                tags.verify(self.root, self.sha)

    def test_existing_publication_is_idempotent(self):
        report = tags.verify(self.root, self.sha, self.version)
        binding = json.dumps({a: d["sha256"] for a, d in report["images"].items()}, sort_keys=True)
        def existing(*args):
            if args[0] == "ls-remote":
                return self.sha+"\trefs/tags/release\n"+self.sha+"\trefs/tags/"+self.version
            if args[0] == "for-each-ref":
                return binding
            if args[0] == "rev-parse":
                return self.sha
            raise AssertionError(args)
        with patch.object(tags, "git", existing), patch("subprocess.run") as run:
            tags.publish(report, "release", "https://example.invalid/run")
            run.assert_not_called()
