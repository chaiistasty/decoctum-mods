"""Build deterministic Horizon source archives from the pinned modules only."""

import hashlib
import json
from pathlib import Path
import tomllib
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED

ROOT = Path(__file__).resolve().parent
MODULES = ("inventory-care", "advancement-notices")


def package(folder, output, profile):
    path = folder / "horizon-native.json"
    manifest = json.loads(path.read_text())
    mod = "decoctum_" + folder.name.replace("-", "_")
    package_meta = tomllib.loads((folder / "Cargo.toml").read_text())["package"]
    version = package_meta["version"]
    expected = dict(
        id=mod,
        version=version,
        game=profile["minecraft"],
        horizon=profile["horizon_revision"],
        hooks=profile["native_hooks"],
        mixins=profile["horizon_mixins_revision"],
    )
    for field, value in expected.items():
        if manifest.get(field) != value:
            raise ValueError(f"{mod}: check {field} against the pinned profile")
    bundle = folder / "mixins" / mod
    spec = bundle / "horizon-mixin.toml"
    mixin = tomllib.loads(spec.read_text())
    if (
        mixin["mod"]["id"],
        mixin["mod"]["version"],
        mixin["compatibility"]["horizon_revision"],
    ) != (mod, version, expected["horizon"]):
        raise ValueError("Mixin identity, version or revision does not match")
    names = {row["source"] for row in mixin["module"]}
    names.update(row["helper"] for row in mixin["injection"])
    if any(Path(n).name != n or not n.endswith(".rs") or "\\" in n for n in names):
        raise ValueError("Mixin sources must be local Rust files")
    files = [path, spec, bundle / "LICENSE"] + [bundle / n for n in names]
    if (bundle / "README.md").exists():
        files.append(bundle / "README.md")
    contents = {}
    for source in files:
        if source.is_symlink() or source.resolve() != source or not source.is_file():
            raise ValueError(f"Expected a regular source file: {source}")
        contents[source.relative_to(folder).as_posix()] = source.read_bytes()
    output.mkdir(exist_ok=True, parents=True)
    artifact = output / f"{mod}-{version}.hnmod"
    with ZipFile(artifact, "w") as archive:
        for name, data in sorted(contents.items()):
            info = ZipInfo(name, date_time=(2026, 1, 1, 0, 0, 0))
            info.external_attr = 0o100644 << 16
            archive.writestr(info, data, compress_type=ZIP_DEFLATED)
    return artifact


def main():
    profile = json.loads((ROOT / "engine.json").read_text())
    output = ROOT / "dist"
    checksums = []
    for folder in MODULES:
        path = package(ROOT / folder, output, profile)
        checksums.append(
            f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {path.name}\n"
        )
    (output / "SHA256SUMS").write_text("".join(checksums), encoding="utf-8")
    print("".join(checksums), end="")


if __name__ == "__main__":
    main()
