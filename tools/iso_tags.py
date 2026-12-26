"""Bind ISO tags to both LiveCDs and all three QEMU desktop reports from one run."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import re
import subprocess

if __package__:
    from .release_gate import validate as qualified
else:
    from release_gate import validate as qualified

VERSION = re.compile(r"v(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)(?:-(?:alpha|beta|rc)\.[1-9]\d*)?", re.ASCII)
STAGES = ["locale", "live", "launcher", "files"]
BOOTS = {
    "amd64": ("linwin-livecd-serial-amd64", "linwin-uefi-diagnostics-amd64"),
    "i386": ("linwin-livecd-serial-i386",),
}


def require(ok, message):
    if not ok:
        raise ValueError(message)


def verify_boot(folder, digest, uefi):
    evidence = folder / "evidence"
    report = json.loads((evidence / "result.json").read_text())
    require(report["passed"] is True and report["sha256"] == digest, "boot/image mismatch")
    require((folder / "image-sha256.txt").read_text().split() == [digest, "livecd.iso"],
            "invalid boot checksum file")
    require([s[0] for s in report["stages"]] == STAGES, "missing or unordered desktop evidence")
    last = -1
    for stage, seconds in report["stages"]:
        require(last < seconds < 610, "invalid timing")
        last = seconds
        with (evidence / (stage + ".png")).open("rb") as f:
            require(f.read(8) == b"\x89PNG\r\n\x1a\n", "screenshot missing or corrupt")
    args = report["args"]
    require("-cdrom" in args and "-nic" in args and args[args.index("-nic")+1] == "none",
            "expected diskless test with network disabled")
    require(any("OVMF_CODE" in a for a in args) == uefi, "firmware mismatch")
    return report["stages"]


def verify(root, sha, version="", acceptance=Path("release-evidence")):
    require(re.fullmatch(r"[a-f0-9]{40}", sha), "invalid source SHA")
    require(not version or VERSION.fullmatch(version), "invalid version")
    images = {}
    for arch, tests in BOOTS.items():
        iso = root / ("linwin-livecd-" + arch) / "livecd.iso"
        require(iso.is_file() and not iso.is_symlink() and iso.stat().st_size, "ISO missing")
        with iso.open("rb") as stream:
            digest = hashlib.file_digest(stream, "sha256").hexdigest()
        build = root / ("linwin-firmware-metadata-" + arch) / "final" / "build.json"
        info = json.loads(build.read_text())
        name = "x64" if arch == "amd64" else "x86"
        require(info["arch"] == name and info["sha256"] == digest, "build/image mismatch")
        checks = {}
        for folder in tests:
            uefi = "uefi" in folder
            checks["uefi" if uefi else "bios"] = verify_boot(root / folder, digest, uefi)
        if version and "-" not in version:
            doc = json.loads((acceptance / (name + ".json")).read_text())
            require(qualified(doc) and doc["architecture"] == name and doc["image_sha256"] == digest,
                    "stable release requires complete image-specific evidence")
        images[name] = {"sha256": digest, "bytes": iso.stat().st_size, "boots": checks}
    require(images["x64"]["sha256"] != images["x86"]["sha256"], "duplicate ISO")
    return {"commit": sha, "version": version, "images": images}


def git(*args):
    return subprocess.check_output(["git", *args], text=True).strip()


def channel_for_push(version):
    """Only the first validated main build for a new prerelease can claim it."""
    require(VERSION.fullmatch(version), "invalid version in RELEASE_VERSION")
    if "-" not in version:
        # Stable releases require a deliberate dispatch and the evidence gate.
        return "nightly"
    if git("ls-remote", "--refs", "--tags", "origin", "refs/tags/" + version):
        return "nightly"
    return "both"


def plan(channel, version, sha, date):
    require(channel in ("nightly", "release", "both"), "unknown channel")
    require(re.fullmatch("[a-f0-9]{40}", sha), "invalid commit")
    tags = {}
    if channel != "release":
        tags["nightly"] = f"nightly-{date:%Y-%m-%d}-{sha[:12]}"
    if channel != "nightly":
        require(VERSION.fullmatch(version), "expected a versioned ISO release")
        tags["release"] = version
    return tags


def publish(report, channel, run_url):
    sha = report["commit"]
    require(git("rev-parse", "HEAD") == sha, "unexpected checkout")
    tags = plan(channel, report["version"], sha, datetime.now(timezone.utc))
    # Immutable annotated snapshots. Rolling aliases change together or not at all.
    remote = dict((line.split()[1], line.split()[0]) for line in
                  git("ls-remote", "--refs", "--tags", "origin").splitlines())
    leases, refs = [], []
    binding = json.dumps({a: d["sha256"] for a, d in report["images"].items()}, sort_keys=True)
    for alias, snapshot in tags.items():
        ref = "refs/tags/" + alias
        version_ref = "refs/tags/" + snapshot
        if version_ref in remote:
            require(git("rev-parse", version_ref) == remote[version_ref] and
                    git("rev-parse", version_ref+"^{commit}") == sha and
                    binding in git("for-each-ref", "--format=%(contents)", version_ref).splitlines(),
                    "immutable snapshot already exists for a different build")
        else:
            subprocess.run(["git", "tag", "-a", snapshot, sha, "-m",
                            "Lin-Win ISO artifacts\n" + binding + "\n" + run_url], check=True)
            refs.append(version_ref+":"+version_ref)
        old = remote.get(ref, "")
        if old and old != sha:
            require(git("rev-parse", ref) == old, "tag changed during publication")
            git("merge-base", "--is-ancestor", ref+"^{commit}", sha)
        if old != sha:
            leases.append("--force-with-lease=" + ref + ":" + old)
            refs.append(sha + ":" + ref)
    if refs:
        subprocess.run(["git", "push", "--atomic", *leases, "origin", *refs], check=True)
    for alias, snapshot in tags.items():
        actual = git("ls-remote", "origin", "refs/tags/"+alias, "refs/tags/"+snapshot+"^{}")
        require(len(actual.splitlines()) == 2 and all(r.split()[0] == sha for r in actual.splitlines()),
                "remote tag verification failed")
        print(alias, snapshot, sha)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("artifacts", type=Path)
    parser.add_argument("sha")
    parser.add_argument("channel", choices=["nightly", "release", "both", "auto"])
    parser.add_argument("--version", default="")
    parser.add_argument("--run-url", required=True)
    parser.add_argument("--publish", action="store_true")
    parser.add_argument("--github-output", type=Path)
    args = parser.parse_args()
    channel = channel_for_push(args.version) if args.channel == "auto" else args.channel
    version = "" if channel == "nightly" else args.version
    plan(channel, version, args.sha, datetime.now(timezone.utc))
    manifest = verify(args.artifacts, args.sha, version)
    print(json.dumps(manifest, indent=2))
    if args.github_output:
        # Keep the initial choice across the artifact upload and the atomic push.
        with args.github_output.open("a", encoding="utf-8") as outputs:
            outputs.write(f"channel={channel}\nversion={version}\n")
    if args.publish:
        publish(manifest, channel, args.run_url)
