"""Exercise the same nested update policy as QEMU's pinned TPM dependency."""
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

from tools import verify_upstream


def git(root, *args):
    return subprocess.check_output(
        ["git", "-c", "protocol.file.allow=always", "-c", "user.name=Test",
         "-c", "user.email=test@example.invalid", *args],
        cwd=root, text=True, stderr=subprocess.PIPE).strip()


class VerifySources(unittest.TestCase):
    def test_explicit_checkout_respects_gitlinks(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            leaf, parent, project, checkout = (root / s for s in ("leaf", "parent", "project", "checkout"))
            for folder in (leaf, parent, project):
                folder.mkdir()
                git(folder, "init", "-q")
            (leaf / "sample").write_text("clean")
            git(leaf, "add", "sample")
            git(leaf, "commit", "-qm", "leaf")
            git(parent, "submodule", "add", str(leaf), "external/leaf")
            git(parent, "config", "-f", ".gitmodules", "submodule.external/leaf.update", "none")
            git(parent, "commit", "-qam", "deliberately skipped")
            git(project, "submodule", "add", str(parent), "upstream/parent")
            lock = {"sources": [{"name": "Parent", "commit": git(parent, "rev-parse", "HEAD")}]}
            (project / "upstream/sources.lock.json").write_text(json.dumps(lock))
            git(project, "add", ".")
            git(project, "commit", "-qm", "fixture")
            git(root, "clone", "--recursive", str(project), str(checkout))
            with patch.object(verify_upstream, "ROOT", checkout):
                with self.assertRaisesRegex(SystemExit, "Nested submodule mismatch"):
                    verify_upstream.verify()
                git(checkout, "submodule", "update", "--init", "--recursive", "--checkout")
                verify_upstream.verify()
                verify_upstream.verify("parent")
                with self.assertRaisesRegex(SystemExit, "Unknown upstream"):
                    verify_upstream.verify("missing")
                (checkout / "upstream/parent/external/leaf/sample").write_text("dirty")
                with self.assertRaisesRegex(SystemExit, "Dirty checkout"):
                    verify_upstream.verify("parent")
